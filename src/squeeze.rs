use std::{cmp::Reverse, collections::BTreeSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    compression::estimate_tokens,
    index::{retrieval_terms, search_index, RepoAtom, RepoIndex},
};

const SIG_TEST: u16 = 1 << 2;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SqueezeReport {
    pub schema: String,
    pub query: String,
    pub mode: String,
    pub local_only: bool,
    pub provider_calls: u64,
    pub budget_tokens: u64,
    pub indexed_tokens: u64,
    pub source_tokens: u64,
    pub squeezed_tokens: u64,
    pub used_tokens: u64,
    pub omitted_tokens: u64,
    pub context_reduction_x: f64,
    pub quarks_used: usize,
    pub evidence: Vec<SqueezedEvidence>,
    pub text: String,
    pub boundary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SqueezedEvidence {
    pub id: String,
    pub path: String,
    pub start_line: usize,
    pub end_line: usize,
    pub source_tokens: u64,
    pub excerpt_tokens: u64,
    pub matched_terms: Vec<String>,
    pub excerpt_hash: String,
    pub excerpt: String,
    /// One-based source line for each excerpt line; empty when the atom text no longer maps 1:1 onto its range.
    #[serde(default)]
    pub line_numbers: Vec<usize>,
}

struct Candidate<'a> {
    atom: &'a RepoAtom,
    matched_terms: Vec<String>,
    excerpt: String,
    line_numbers: Vec<usize>,
    excerpt_tokens: u64,
    header: String,
}

pub fn squeeze_context(
    index: &RepoIndex,
    query: &str,
    budget_tokens: u64,
    limit: usize,
) -> SqueezeReport {
    let budget_tokens = budget_tokens.clamp(96, 20_000);
    let limit = limit.clamp(1, 16);
    let indexed_tokens = index.total_tokens();
    let terms = squeeze_terms(query);
    let mut text = format!(
        "# Qorx squeezed context\nquery: {query}\nbudget_tokens: {budget_tokens}\nindexed_tokens: {indexed_tokens}\n"
    );
    let mut used_tokens = estimate_tokens(&text);
    let mut source_tokens = 0;
    let mut squeezed_tokens = 0;
    let mut evidence = Vec::new();
    let atoms_by_id = index.atom_lookup();
    let mut candidates = Vec::new();

    for hit in search_index(index, query, 96) {
        let Some(atom) = atoms_by_id.get(hit.id.as_str()).copied() else {
            continue;
        };
        if is_test_like(atom) && !query_wants_tests(&terms) {
            continue;
        }
        let matched_terms = matched_terms(atom, &terms);
        if matched_terms.is_empty() {
            continue;
        }
        let (excerpt, line_numbers) = squeeze_atom(atom, &terms);
        if excerpt.is_empty() {
            continue;
        }
        if is_fixture_echo(atom, &excerpt) {
            continue;
        }
        let excerpt_tokens = estimate_tokens(&excerpt);
        let header = format!(
            "\n## {}:{}-{} id={} source_tokens={} excerpt_tokens={} score={}\n",
            atom.path,
            atom.start_line,
            atom.end_line,
            atom.id,
            atom.token_estimate,
            excerpt_tokens,
            hit.score
        );
        if used_tokens + estimate_tokens(&header) + excerpt_tokens > budget_tokens {
            continue;
        }
        candidates.push(Candidate {
            atom,
            matched_terms,
            excerpt,
            line_numbers,
            excerpt_tokens,
            header,
        });
        if limit == 1 {
            break;
        }
    }

    // The best-ranked hit that fits goes first; after that, prefer hits adding uncovered
    // query terms, then search rank. Identical excerpts wait until nothing else fits.
    let mut covered: BTreeSet<String> = BTreeSet::new();
    let mut seen_excerpts: BTreeSet<String> = BTreeSet::new();
    while evidence.len() < limit && !candidates.is_empty() {
        let pick = if evidence.is_empty() {
            0
        } else {
            (0..candidates.len())
                .min_by_key(|&rank| {
                    let candidate = &candidates[rank];
                    let fresh = candidate
                        .matched_terms
                        .iter()
                        .filter(|term| !covered.contains(*term))
                        .count();
                    (
                        seen_excerpts.contains(&candidate.excerpt),
                        Reverse(fresh),
                        rank,
                    )
                })
                .unwrap_or(0)
        };
        let candidate = candidates.remove(pick);
        let needed = estimate_tokens(&candidate.header) + candidate.excerpt_tokens;
        if used_tokens + needed > budget_tokens {
            continue;
        }
        let atom = candidate.atom;
        used_tokens += needed;
        source_tokens += atom.token_estimate;
        squeezed_tokens += candidate.excerpt_tokens;
        text.push_str(&candidate.header);
        text.push_str(&candidate.excerpt);
        text.push('\n');
        covered.extend(candidate.matched_terms.iter().cloned());
        seen_excerpts.insert(candidate.excerpt.clone());
        evidence.push(SqueezedEvidence {
            id: atom.id.clone(),
            path: atom.path.clone(),
            start_line: atom.start_line,
            end_line: atom.end_line,
            source_tokens: atom.token_estimate,
            excerpt_tokens: candidate.excerpt_tokens,
            matched_terms: candidate.matched_terms,
            excerpt_hash: excerpt_hash(&candidate.excerpt),
            excerpt: candidate.excerpt,
            line_numbers: candidate.line_numbers,
        });
    }

    let omitted_tokens = indexed_tokens.saturating_sub(used_tokens.min(indexed_tokens));
    let context_reduction_x = indexed_tokens.max(1) as f64 / used_tokens.max(1) as f64;
    SqueezeReport {
        schema: "qorx.squeeze.v1".to_string(),
        query: query.to_string(),
        mode: "extractive_query_squeeze".to_string(),
        local_only: true,
        provider_calls: 0,
        budget_tokens,
        indexed_tokens,
        source_tokens,
        squeezed_tokens,
        used_tokens,
        omitted_tokens,
        context_reduction_x,
        quarks_used: evidence.len(),
        evidence,
        text,
        boundary: "Squeeze is extractive and local: it keeps only query-relevant lines from indexed quarks, preserves citations and hashes, and uses no model calls or generated missing context.".to_string(),
    }
}

fn squeeze_atom(atom: &RepoAtom, terms: &[String]) -> (String, Vec<usize>) {
    let mut unique = BTreeSet::new();
    let mut ranked = atom
        .text
        .lines()
        .enumerate()
        .filter_map(|(idx, line)| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                return None;
            }
            let lower = trimmed.to_lowercase();
            let hits = terms
                .iter()
                .enumerate()
                .filter(|(_, term)| lower.contains(term.as_str()))
                .map(|(term_idx, _)| term_idx)
                .collect::<Vec<_>>();
            if hits.is_empty() || !unique.insert(trimmed) {
                return None;
            }
            Some((idx, hits, trimmed))
        })
        .collect::<Vec<_>>();
    // Greedy: best line first, then lines adding uncovered terms; a repeated line is kept once.
    let mut covered = vec![false; terms.len()];
    let mut picked: Vec<(usize, &str)> = Vec::new();
    while picked.len() < 4 && !ranked.is_empty() {
        let Some(best) = (0..ranked.len()).min_by_key(|&i| {
            let (idx, hits, _) = &ranked[i];
            let fresh = hits.iter().filter(|&&term_idx| !covered[term_idx]).count();
            (Reverse(fresh), Reverse(hits.len()), *idx)
        }) else {
            break;
        };
        let (idx, hits, line) = ranked.swap_remove(best);
        for term_idx in hits {
            covered[term_idx] = true;
        }
        picked.push((idx, line));
    }
    picked.sort_by_key(|(idx, _)| *idx);
    let offsets = picked.iter().map(|(idx, _)| *idx).collect::<Vec<_>>();
    let excerpt = picked
        .into_iter()
        .map(|(_, line)| line)
        .collect::<Vec<_>>()
        .join("\n");
    (excerpt, original_line_numbers(atom, &offsets))
}

fn original_line_numbers(atom: &RepoAtom, offsets: &[usize]) -> Vec<usize> {
    // Indexing trims blank edge lines, so offsets are only exact while the text still fills its range.
    let span = atom
        .end_line
        .checked_sub(atom.start_line)
        .and_then(|lines| lines.checked_add(1));
    if atom.start_line == 0 || span != Some(atom.text.lines().count()) {
        return Vec::new();
    }
    offsets
        .iter()
        .map(|offset| atom.start_line + offset)
        .collect()
}

fn matched_terms(atom: &RepoAtom, terms: &[String]) -> Vec<String> {
    let haystack = format!("{} {} {}", atom.path, atom.symbols.join(" "), atom.text).to_lowercase();
    terms
        .iter()
        .filter(|term| haystack.contains(term.as_str()))
        .cloned()
        .collect()
}

fn meaningful_terms(text: &str) -> Vec<String> {
    let mut terms = BTreeSet::new();
    let mut current = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            current.push(ch.to_ascii_lowercase());
        } else {
            push_term(&mut terms, &mut current);
        }
    }
    push_term(&mut terms, &mut current);
    terms.into_iter().collect()
}

fn squeeze_terms(text: &str) -> Vec<String> {
    let mut terms = meaningful_terms(text).into_iter().collect::<BTreeSet<_>>();
    for term in retrieval_terms(&text.to_lowercase()) {
        if term.len() >= 3 && !is_stopword(&term) {
            terms.insert(term);
        }
    }
    terms.into_iter().collect()
}

fn push_term(terms: &mut BTreeSet<String>, current: &mut String) {
    if current.len() >= 3 && !is_stopword(current) {
        terms.insert(std::mem::take(current));
    }
    current.clear();
}

fn is_stopword(term: &str) -> bool {
    matches!(
        term,
        "and"
            | "are"
            | "before"
            | "for"
            | "from"
            | "into"
            | "qorx"
            | "that"
            | "the"
            | "this"
            | "with"
    )
}

fn excerpt_hash(excerpt: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(excerpt.as_bytes());
    format!("{:x}", hasher.finalize())[..16].to_string()
}

fn is_fixture_echo(atom: &RepoAtom, excerpt: &str) -> bool {
    let path = atom.path.replace('\\', "/").to_lowercase();
    let text = format!("{}\n{}", atom.text, excerpt).to_lowercase();
    let test_path = path.starts_with("tests/") || path.contains("/tests/");
    let cli_fixture = text.contains(".args(") || text.contains("cargo_bin_exe_qorx");
    let rust_unit_test = text.contains("#[test]") || text.contains("mod tests");
    (test_path || cli_fixture || rust_unit_test)
        && (text.contains("squeeze")
            || text.contains("strict-answer")
            || text.contains("judge")
            || text.contains("agent")
            || text.contains("marvin"))
}

fn is_test_like(atom: &RepoAtom) -> bool {
    let path = atom.path.replace('\\', "/").to_lowercase();
    path.starts_with("tests/")
        || path.contains("/tests/")
        || path.contains("_test.")
        || path.contains(".test.")
        || path.contains(".spec.")
        || atom.signal_mask & SIG_TEST != 0
        || atom.text.contains("#[test]")
        || atom.text.contains("mod tests")
}

fn query_wants_tests(terms: &[String]) -> bool {
    terms
        .iter()
        .any(|term| matches!(term.as_str(), "test" | "tests" | "spec" | "fixture"))
}

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use crate::index::{RepoAtom, RepoIndex};

    #[test]
    fn squeeze_removes_non_matching_lines() {
        let index = RepoIndex {
            root: "test".to_string(),
            updated_at: Utc::now(),
            atoms: vec![RepoAtom {
                id: "qva_test".to_string(),
                path: "docs/proof.md".to_string(),
                start_line: 1,
                end_line: 3,
                hash: "abc".to_string(),
                token_estimate: 80,
                symbols: vec![],
                signal_mask: 0,
                vector: vec![],
                text: "provider savings proof line\nunrelated filler\nrouted provider evidence"
                    .to_string(),
            }],
        };

        let report = super::squeeze_context(&index, "provider evidence", 160, 2);

        assert_eq!(report.evidence.len(), 1);
        assert!(report.text.contains("provider savings proof line"));
        assert!(!report.text.contains("unrelated filler"));
    }

    #[test]
    fn squeeze_ignores_cli_fixture_echoes_in_tests() {
        let index = RepoIndex {
            root: "test".to_string(),
            updated_at: Utc::now(),
            atoms: vec![
                RepoAtom {
                    id: "qva_fixture".to_string(),
                    path: "tests/research_features.rs".to_string(),
                    start_line: 1,
                    end_line: 4,
                    hash: "fixture".to_string(),
                    token_estimate: 40,
                    symbols: vec![],
                    signal_mask: 0,
                    vector: vec![],
                    text: ".args([\"squeeze\", \"production gate provider savings\"])\n\"text\": \"production gate provider savings fixture\"".to_string(),
                },
                RepoAtom {
                    id: "qva_real".to_string(),
                    path: "src/money.rs".to_string(),
                    start_line: 1,
                    end_line: 2,
                    hash: "real".to_string(),
                    token_estimate: 40,
                    symbols: vec![],
                    signal_mask: 0,
                    vector: vec![],
                    text: "production gate requires routed provider savings evidence".to_string(),
                },
            ],
        };

        let report = super::squeeze_context(&index, "production gate provider savings", 200, 4);

        assert!(report.text.contains("routed provider savings evidence"));
        assert!(!report.text.contains(".args("));
        assert!(report
            .evidence
            .iter()
            .all(|item| item.path != "tests/research_features.rs"));
    }

    #[test]
    fn squeeze_skips_test_quarks_for_non_test_queries() {
        let index = RepoIndex {
            root: "test".to_string(),
            updated_at: Utc::now(),
            atoms: vec![
                RepoAtom {
                    id: "qva_unit_test".to_string(),
                    path: "src/proxy.rs".to_string(),
                    start_line: 1,
                    end_line: 8,
                    hash: "test".to_string(),
                    token_estimate: 40,
                    symbols: vec!["qorx_headers_mark_routed_provider_savings".to_string()],
                    signal_mask: 4,
                    vector: vec![],
                    text: "#[test]\nfn qorx_headers_mark_routed_provider_savings() {}".to_string(),
                },
                RepoAtom {
                    id: "qva_money".to_string(),
                    path: "src/money.rs".to_string(),
                    start_line: 1,
                    end_line: 2,
                    hash: "money".to_string(),
                    token_estimate: 40,
                    symbols: vec![],
                    signal_mask: 0,
                    vector: vec![],
                    text: "production gate requires routed provider savings evidence".to_string(),
                },
            ],
        };

        let report = super::squeeze_context(&index, "production gate provider savings", 200, 4);

        assert!(report.text.contains("routed provider savings evidence"));
        assert!(!report
            .text
            .contains("qorx_headers_mark_routed_provider_savings"));
    }

    #[test]
    fn squeeze_keeps_alias_only_business_config_hits() {
        let index = RepoIndex {
            root: "test".to_string(),
            updated_at: Utc::now(),
            atoms: vec![RepoAtom {
                id: "qva_gateway".to_string(),
                path: "ops/gateway_entrance.conf".to_string(),
                start_line: 1,
                end_line: 2,
                hash: "gateway".to_string(),
                token_estimate: 24,
                symbols: vec![],
                signal_mask: 0,
                vector: vec![],
                text: "SERVICE_GATEWAY_ENTRANCE=5433\nprod-v2 ingress opened".to_string(),
            }],
        };

        let report =
            super::squeeze_context(&index, "What DB_PORT should production connect to?", 200, 4);

        assert!(report
            .evidence
            .iter()
            .any(|item| item.path == "ops/gateway_entrance.conf"));
    }

    fn atom(id: &str, path: &str, start_line: usize, end_line: usize, text: &str) -> RepoAtom {
        RepoAtom {
            id: id.to_string(),
            path: path.to_string(),
            start_line,
            end_line,
            hash: id.to_string(),
            token_estimate: 40,
            symbols: vec![],
            signal_mask: 0,
            vector: vec![],
            text: text.to_string(),
        }
    }

    fn index_of(atoms: Vec<RepoAtom>) -> RepoIndex {
        RepoIndex {
            root: "test".to_string(),
            updated_at: Utc::now(),
            atoms,
        }
    }

    #[test]
    fn squeeze_skips_identical_evidence_when_a_different_hit_exists() {
        let index = index_of(vec![
            atom(
                "qva_money",
                "src/money.rs",
                1,
                1,
                "production gate requires routed provider savings evidence",
            ),
            atom(
                "qva_mirror",
                "src/money_mirror.rs",
                1,
                1,
                "production gate requires routed provider savings evidence",
            ),
            atom(
                "qva_release",
                "src/release.rs",
                1,
                1,
                "production gate stays shut until provider savings clear",
            ),
        ]);
        let query = "production gate provider savings";
        let top = crate::index::search_index(&index, query, 1)[0].id.clone();

        let report = super::squeeze_context(&index, query, 400, 2);

        assert_eq!(report.evidence.len(), 2);
        assert_eq!(report.evidence[0].id, top);
        assert_ne!(report.evidence[0].excerpt, report.evidence[1].excerpt);
        assert!(report.evidence.iter().any(|item| item.id == "qva_release"));
    }

    #[test]
    fn squeeze_prefers_hits_that_cover_new_query_terms() {
        let index = index_of(vec![
            atom(
                "qva_money",
                "src/money.rs",
                1,
                1,
                "production gate requires routed provider savings evidence",
            ),
            atom(
                "qva_payout",
                "src/payout.rs",
                1,
                1,
                "provider savings routed through the production gate",
            ),
            atom(
                "qva_ledger",
                "docs/books.md",
                1,
                1,
                "ledger totals reconcile nightly",
            ),
        ]);
        let query = "production gate provider savings ledger";
        let top = crate::index::search_index(&index, query, 1)[0].id.clone();

        let report = super::squeeze_context(&index, query, 400, 2);

        assert_eq!(report.evidence.len(), 2);
        assert_eq!(report.evidence[0].id, top);
        assert_eq!(report.evidence[1].id, "qva_ledger");
        assert_eq!(report.quarks_used, 2);
        assert!(report.used_tokens <= report.budget_tokens);
    }

    #[test]
    fn squeeze_reports_original_line_numbers_for_non_adjacent_lines() {
        let index = index_of(vec![atom(
            "qva_settle",
            "src/settle.rs",
            40,
            44,
            "fn settle() {\n    let gate = production_gate();\n    log_debug(\"noise\");\n    provider_savings(gate)\n}",
        )]);

        let report = super::squeeze_context(&index, "production gate provider savings", 200, 2);

        let item = &report.evidence[0];
        assert_eq!((item.start_line, item.end_line), (40, 44));
        assert_eq!(
            item.excerpt,
            "let gate = production_gate();\nprovider_savings(gate)"
        );
        assert_eq!(item.line_numbers, vec![41, 43]);
    }

    #[test]
    fn squeeze_leaves_line_numbers_empty_when_range_is_ambiguous() {
        // Ten recorded lines but four text lines: trimmed blank edges make offsets unknowable.
        let index = index_of(vec![atom(
            "qva_money",
            "src/money.rs",
            81,
            90,
            "production gate requires routed provider savings evidence\nfiller alpha beta\nfiller unrelated screen copy\nrouted provider requests must be observed",
        )]);

        let report = super::squeeze_context(&index, "production gate provider evidence", 200, 2);

        assert_eq!(report.evidence[0].start_line, 81);
        assert!(report.evidence[0].line_numbers.is_empty());
    }

    #[test]
    fn squeeze_drops_repeated_lines_within_an_excerpt() {
        let index = index_of(vec![atom(
            "qva_repeat",
            "docs/proof.md",
            1,
            3,
            "provider evidence logged\nprovider evidence logged\nprovider savings proof",
        )]);

        let report = super::squeeze_context(&index, "provider evidence", 200, 2);

        assert_eq!(
            report.evidence[0].excerpt,
            "provider evidence logged\nprovider savings proof"
        );
        assert_eq!(report.evidence[0].line_numbers, vec![1, 3]);
    }

    #[test]
    fn squeezed_evidence_without_line_numbers_still_deserializes() {
        let item: super::SqueezedEvidence = serde_json::from_str(
            r#"{"id":"qva","path":"a.rs","start_line":1,"end_line":2,"source_tokens":4,
            "excerpt_tokens":2,"matched_terms":["gate"],"excerpt_hash":"abc","excerpt":"gate"}"#,
        )
        .expect("legacy evidence");

        assert!(item.line_numbers.is_empty());
    }
}
