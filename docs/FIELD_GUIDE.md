# Qorx field guide

Fifty questions you can answer from two real codebases with Qorx. Follow an Express request from dispatch through the response, then look inside Click to build and test Python command-line apps.

Each example gives you a developer question, an evidence query you can run, and the answer with a link to the relevant source at a fixed commit. Use `search` to locate a source range and `squeeze` to extract matching lines. The answers below were written from those source files.

## Set up the two repositories

Install [Qorx CLI 1.0.9](https://github.com/bbrainfuckk/qorx/releases/tag/v1.0.9) and Git. The commands were verified with the public Windows x64 release of 1.0.7. The same Git and Qorx commands are available for macOS and Linux. You only need the target source files, so there is no need to install Express or Click or configure an AI provider.

From a scratch folder, clone and check out the pinned commits:

```sh
git clone https://github.com/expressjs/express.git
git -C express checkout --detach cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4
git clone https://github.com/pallets/click.git
git -C click checkout --detach fd183b2ced1cb5857784fe7fb22f4982f671f098
```

The CLI reads and writes the index in its Qorx data folder. Give this terminal its own `QORX_HOME` to keep the guide's index separate from your normal workspace. Run the setup and examples in the same terminal.

**PowerShell from the scratch folder**

```powershell
$env:QORX_HOME = Join-Path (Get-Location) ".qorx-field-guide"
```

**Bash or Zsh from the scratch folder**

```sh
export QORX_HOME="$PWD/.qorx-field-guide"
```

Each setup below indexes a source subdirectory to keep results focused. All examples in a repository use the index from its setup command. Qorx reports paths relative to that indexed folder, so an Express result of `request.js` points to `lib/request.js`.

A `search` result provides a path and range to open. A `squeeze` result provides those citations plus an excerpt. When an excerpt gives a useful lead, open the linked source around that range to read the full branch or function.

## Express 5.1.0

Use these examples from the Express checkout.

```sh
cd express
qorx index lib
```

### Follow request dispatch

#### 1. Where does Express wire the application's final response handler?

```sh
qorx squeeze "app.handle" --budget-tokens 1400 --limit 8
```

Express prepares the final handler, sets request and response prototypes and locals, then hands the request to its router. [`lib/application.js:152–179`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/application.js#L152-L179)

#### 2. How does an Express app distinguish ordinary middleware from a mounted sub-app?

```sh
qorx squeeze "app.use" --budget-tokens 1400 --limit 8
```

Ordinary handlers are forwarded to router.use. A mounted sub-app gets a wrapper that calls its handle method and restores the original request and response prototypes. [`lib/application.js:190–246`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/application.js#L190-L246)

#### 3. Where do I create one route object for multiple HTTP methods on a path?

```sh
qorx squeeze "app.route" --budget-tokens 1400 --limit 8
```

app.route returns the route from the app's router, so methods can be chained against the same path. [`lib/application.js:256–260`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/application.js#L256-L260)

#### 4. Where is a parameter precondition registered?

```sh
qorx squeeze "app.param" --budget-tokens 1400 --limit 8
```

app.param delegates the named callback to the app router. It also handles an array of parameter names by registering each. [`lib/application.js:322–336`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/application.js#L322-L336)

#### 5. What does app.listen hand back to code that needs to close the server?

```sh
qorx squeeze "app.listen" --budget-tokens 1400 --limit 8
```

It creates and returns a Node HTTP server listening with the supplied arguments. [`lib/application.js:598–617`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/application.js#L598-L617)

#### 6. Where is the application's router configured?

```sh
qorx search "caseSensitive:" --limit 6
```

The router getter creates it only on first use and passes the app's case-sensitive and strict routing settings. [`lib/application.js:75–82`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/application.js#L75-L82)

#### 7. How can I attach one handler to every HTTP method for a path?

```sh
qorx squeeze "app.all" --budget-tokens 1400 --limit 8
```

app.all creates a route and registers the handlers for every method in Express's method list. [`lib/application.js:494–508`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/application.js#L494-L508)

#### 8. What happens when I call app.get with one argument?

```sh
qorx search "app.get" --limit 6
```

The generated method treats that call as a settings lookup. Calls with handlers register the route. [`lib/application.js:473–486`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/application.js#L473-L486)

### Understand requests

#### 9. Which setting controls whether an upstream HTTPS header is honored?

```sh
qorx search "X-Forwarded-Proto" --limit 6
```

req.protocol starts from socket encryption and consults X-Forwarded-Proto only when the immediate peer is trusted. [`lib/request.js:284–301`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/request.js#L284-L301)

#### 10. When does Express derive the request host from a proxy header?

```sh
qorx squeeze "X-Forwarded-Host" --budget-tokens 1400 --limit 8
```

It uses X-Forwarded-Host for a trusted immediate peer, otherwise it falls back to Host. [`lib/request.js:405–420`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/request.js#L405-L420)

#### 11. What supplies req.ip behind a trusted reverse proxy?

```sh
qorx squeeze "proxyaddr" --budget-tokens 1400 --limit 8
```

req.ip calls proxy-addr with the app's compiled trust proxy function. [`lib/request.js:330–331`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/request.js#L330-L331)

#### 12. How is the order of req.ips determined?

```sh
qorx squeeze "proxyaddr.all" --budget-tokens 1400 --limit 8
```

Express obtains addresses from proxy-addr, reverses them, then removes the socket address. [`lib/request.js:347–353`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/request.js#L347-L353)

#### 13. Where does Express parse a URL's query string?

```sh
qorx squeeze "query parser fn" --budget-tokens 1400 --limit 8
```

The req.query getter consults the app's query parser, parses the raw query when enabled, and returns an empty object with no prototype when disabled. [`lib/request.js:219–229`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/request.js#L219-L229)

#### 14. Which Express helper checks the Content-Type of an incoming body?

```sh
qorx search "req.is" --limit 6
```

req.is delegates the requested type or types to type-is for the current request. [`lib/request.js:257–264`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/request.js#L257-L264)

#### 15. Which request helper parses a byte range against the representation size?

```sh
qorx squeeze "req.range" --budget-tokens 1400 --limit 8
```

req.range passes the Range header and total size to range-parser. It returns undefined when no range header exists. [`lib/request.js:202–211`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/request.js#L202-L211)

#### 16. Which method negotiates a response media type from Accept?

```sh
qorx search "req.accepts" --limit 6
```

req.accepts hands the offered type list to the accepts package through its types method. [`lib/request.js:131–134`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/request.js#L131-L134)

#### 17. When can Express consider a request fresh?

```sh
qorx squeeze "fresh" --budget-tokens 1400 --limit 8
```

req.fresh checks GET or HEAD plus a cacheable response status before comparing request headers with the response validators. [`lib/request.js:457–475`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/request.js#L457-L475)

#### 18. How does Express handle Referer and Referrer spelling in request lookups?

```sh
qorx search "req.get" --limit 6
```

req.get checks both spellings for either of those two names and lowercases ordinary header names. [`lib/request.js:76–84`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/request.js#L76-L84)

### Control responses

#### 19. Where can I find JSON response formatting settings?

```sh
qorx squeeze "res.json" --budget-tokens 1400 --limit 8
```

res.json reads json escape, json replacer and json spaces from the application and sets the JSON content type if none exists. [`lib/response.js:237–252`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/response.js#L237-L252)

#### 20. Who validates the HTTP status passed to res.status?

```sh
qorx squeeze "res.status" --budget-tokens 1400 --limit 8
```

res.status rejects non-integers and integers outside 100 through 999 before assigning statusCode. [`lib/response.js:62–75`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/response.js#L62-L75)

#### 21. How can I send a status code and its standard text together?

```sh
qorx squeeze "res.sendStatus" --budget-tokens 1400 --limit 8
```

res.sendStatus sets the status, sets a text type, and sends the reason phrase or the numeric string as a fallback. [`lib/response.js:326–333`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/response.js#L326-L333)

#### 22. Why does res.sendFile reject a relative path without options?

```sh
qorx search "res.sendFile" --limit 6
```

It requires an absolute path unless the caller supplies a root option. [`lib/response.js:390–406`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/response.js#L390-L406)

#### 23. Where does Express add the attachment filename for a download?

```sh
qorx squeeze "res.download" --budget-tokens 1400 --limit 8
```

res.download builds a Content-Disposition header and delegates file delivery to res.sendFile. [`lib/response.js:438–487`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/response.js#L438-L487)

#### 24. Which API appends a field to the Vary response header?

```sh
qorx squeeze "res.vary" --budget-tokens 1400 --limit 8
```

res.vary validates the presence of a field and delegates the Vary update to the vary package. [`lib/response.js:867–878`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/response.js#L867-L878)

#### 25. How do I turn link relations into a Link response header?

```sh
qorx squeeze "res.links" --budget-tokens 1400 --limit 8
```

res.links formats the supplied relation-to-URL entries as link values and appends them to the existing Link header. [`lib/response.js:95–109`](https://github.com/expressjs/express/blob/cd7d4397c398a3f3ecadeaf9ef6ac1377bd414c4/lib/response.js#L95-L109)

## Click 8.2.1

From the Express checkout, switch to Click and replace the scratch index.

```sh
cd ..
cd click
qorx index src/click
```

### Build command interfaces

#### 26. What object holds a Click command's options and callback?

```sh
qorx squeeze "class Command" --budget-tokens 1400 --limit 8
```

Command stores metadata, parameters and the callback that implements the command. [`src/click/core.py:843–934`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/core.py#L843-L934)

#### 27. How does Click model a command with subcommands?

```sh
qorx squeeze "class Group" --budget-tokens 1400 --limit 8
```

Group extends Command and keeps a mapping of command names to child commands. [`src/click/core.py:1460–1587`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/core.py#L1460-L1587)

#### 28. How can I register a command under an alias?

```sh
qorx squeeze "def add_command" --budget-tokens 1400 --limit 8
```

Group.add_command accepts an explicit name that overrides the child command's own name. [`src/click/core.py:1579–1595`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/core.py#L1579-L1595)

#### 29. How do I pass the current Click context to a callback?

```sh
qorx squeeze "pass_context" --budget-tokens 1400 --limit 8
```

Decorate a callback with pass_context. It retrieves the active context and passes it as the first argument. [`src/click/decorators.py:28–36`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/decorators.py#L28-L36)

#### 30. How do I pass a shared state object without exposing the entire context?

```sh
qorx squeeze "pass_obj" --budget-tokens 1400 --limit 8
```

pass_obj calls the callback with the current context's obj as its first argument. [`src/click/decorators.py:39–48`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/decorators.py#L39-L48)

#### 31. How can a child command request the nearest state object of a particular type?

```sh
qorx squeeze "make_pass_decorator" --budget-tokens 1400 --limit 8
```

make_pass_decorator produces a decorator that finds the nearest matching obj, or ensures an instance when requested. [`src/click/decorators.py:51–96`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/decorators.py#L51-L96)

#### 32. Where do I process the final output of a chain of subcommands?

```sh
qorx squeeze "result_callback" --budget-tokens 1400 --limit 8
```

Register a Group.result_callback. For a chained group Click passes the list of subcommand results. [`src/click/core.py:1690–1722`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/core.py#L1690-L1722)

#### 33. How can I tell whether a value came from an environment variable or the CLI?

```sh
qorx squeeze "get_parameter_source" --budget-tokens 1400 --limit 8
```

Context.get_parameter_source returns the recorded ParameterSource for the named parameter. [`src/click/core.py:824–840`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/core.py#L824-L840)

#### 34. Where does Click report an unknown subcommand?

```sh
qorx squeeze "resolve_command" --budget-tokens 1400 --limit 8
```

Group.resolve_command tries to locate the subcommand, optionally normalizes the token, and fails if it still cannot resolve it outside resilient parsing. [`src/click/core.py:1864–1898`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/core.py#L1864-L1898)

### Choose and validate input types

#### 35. How do I limit a parameter to a finite set of values?

```sh
qorx squeeze "class Choice" --budget-tokens 1400 --limit 8
```

Choice checks the supplied token against configured choices and supports case-insensitive matching. [`src/click/types.py:233–329`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/types.py#L233-L329)

#### 36. Can an out-of-range integer be clamped rather than rejected?

```sh
qorx squeeze "class IntRange" --budget-tokens 1400 --limit 8
```

IntRange accepts clamp=True, which snaps values outside the permitted range to a boundary. [`src/click/types.py:584–613`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/types.py#L584-L613)

#### 37. Where can I configure the accepted date formats?

```sh
qorx squeeze "class DateTime" --budget-tokens 1400 --limit 8
```

DateTime accepts a list of formats and tries those formats when converting the argument. [`src/click/types.py:401–468`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/types.py#L401-L468)

#### 38. Can a command defer opening an output file until it writes?

```sh
qorx squeeze "class File" --budget-tokens 1400 --limit 8
```

Click's File type supports lazy opening, so output can be deferred until I/O is needed. [`src/click/types.py:710–795`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/types.py#L710-L795)

#### 39. Which type validates paths without opening them?

```sh
qorx squeeze "class Path" --budget-tokens 1400 --limit 8
```

Path checks configured properties such as existence, permissions and whether files or directories are permitted, then returns a path instead of an open stream. [`src/click/types.py:835–936`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/types.py#L835-L936)

#### 40. How do I validate an option made of values with different types?

```sh
qorx squeeze "class Tuple" --budget-tokens 1400 --limit 8
```

Tuple uses one converter per position and checks the number of supplied items. [`src/click/types.py:1016–1060`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/types.py#L1016-L1060)

#### 41. What Click type converts a token to a Python UUID?

```sh
qorx squeeze "class UUID" --budget-tokens 1400 --limit 8
```

UUID.convert returns a uuid.UUID and reports a Click parameter error for invalid values. [`src/click/types.py:686–704`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/types.py#L686-L704)

#### 42. How does Click interpret boolean strings from parameters?

```sh
qorx squeeze "class BoolParamType" --budget-tokens 1400 --limit 8
```

BoolParamType recognizes commonly used true and false words such as yes and no, as well as 1 and 0. [`src/click/types.py:661–684`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/types.py#L661-L684)

### Test command behavior

#### 43. Which test helper runs a Click command without starting a shell?

```sh
qorx search "class CliRunner" --limit 6
```

CliRunner.invoke runs the command in an isolated testing context and captures its result. [`src/click/testing.py:225–241`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/testing.py#L225-L241)

#### 44. How can I test a command that creates relative paths without touching my checkout?

```sh
qorx search "isolated_filesystem" --limit 6
```

CliRunner.isolated_filesystem switches into a temporary working directory for the duration of its context. [`src/click/testing.py:537–565`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/testing.py#L537-L565)

#### 45. Where can I set environment overrides for one CLI test invocation?

```sh
qorx search "def invoke" --limit 6
```

CliRunner.invoke accepts env overrides for the isolated invocation. [`src/click/testing.py:423–492`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/testing.py#L423-L492)

#### 46. Where is the exit code exposed after running a test command?

```sh
qorx search "class Result" --limit 6
```

The Result object records exit_code and also carries return_value and the caught exception when applicable. [`src/click/testing.py:147–190`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/testing.py#L147-L190)

#### 47. How do I assert on just stdout in a Click test?

```sh
qorx search "def stdout" --limit 6
```

Result.stdout decodes stdout_bytes separately so assertions can ignore stderr. [`src/click/testing.py:203–207`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/testing.py#L203-L207)

#### 48. How do I verify Click's error stream separately from normal output?

```sh
qorx search "def stderr" --limit 6
```

Result.stderr decodes stderr_bytes for assertions on error output. [`src/click/testing.py:210–214`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/testing.py#L210-L214)

#### 49. How can I test an interactive Click prompt with scripted answers?

```sh
qorx search "def isolation" --limit 6
```

CliRunner's isolation context wraps the provided input as the command's stdin. Pass input through invoke for a normal command test. [`src/click/testing.py:276–301`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/testing.py#L276-L301)

#### 50. Why might a CLI test use Result.output instead of Result.stdout?

```sh
qorx search "Mixing" --limit 6
```

Result.output uses the captured interleaving of stdout and stderr, reproducing the combined stream the user sees. [`src/click/testing.py:191–202`](https://github.com/pallets/click/blob/fd183b2ced1cb5857784fe7fb22f4982f671f098/src/click/testing.py#L191-L202)
