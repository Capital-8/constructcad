# `cc_cli` API

{% raw %}
[← API reference](index.md) · Generated from the source by `cargo run -p api_doc`; edit the doc comments, not this page.

`ccad`: ConstructCraft without a GUI. Runs engine commands from the
command line, from scripts, or for AI agents as an MCP server; all three
use the engine's one command catalog, plus the commands of the plugins
loaded with `--plugins`.

## Modules

| Module | Items | Summary |
|---|---|---|
| [`cc_cli`](#mod-cc_cli) | 0 | `ccad`: ConstructCraft without a GUI. |
| [`cc_cli::mcp`](#mod-cc_cli-mcp) | 4 | A Model Context Protocol server over standard input/output: JSON-RPC 2.0 messages, one per line. |
| [`cc_cli::scaffold`](#mod-cc_cli-scaffold) | 3 | `ccad plugins new <folder> <id> [name=…]`: a new plugin's folder with a command, a button, a setting, translations, an icon, a test and the type definitions of the `ccad` table for the Lua language server. |

<a id="mod-cc_cli"></a>

## `cc_cli`

<sub>`crates/cc_cli/src/main.rs`</sub>

<a id="mod-cc_cli-mcp"></a>

## `cc_cli::mcp`

<sub>`crates/cc_cli/src/mcp.rs`</sub>

A Model Context Protocol server over standard input/output: JSON-RPC 2.0
messages, one per line. Every engine command is an MCP tool with the
same name, description and input schema.
When the ConstructCraft app is running (and the server was not started on
a project of its own), the tools run in the app's open project over the
live link (`cc_engine::live`), so the user sees each change in the
window; otherwise one session of its own lives as long as the server. The
link is looked for until the server's own session has been edited, and
looked for again after the app closes.

**Items:** [`MAX_LINE`](#cc_cli-mcp-max_line) · [`Mcp`](#cc_cli-mcp-mcp) · [`serve`](#cc_cli-mcp-serve) · [`handle`](#cc_cli-mcp-handle)

<a id="cc_cli-mcp-max_line"></a>

### const `MAX_LINE`

```rust
pub const MAX_LINE: usize
```

Longest message line read, in bytes; a longer one is skipped and answered
with a parse error.

<a id="cc_cli-mcp-mcp"></a>

### struct `Mcp`

```rust
pub struct Mcp
```

The server's state: its own session and the link to the app.

*Some fields are private.*

**Methods**

- `pub fn local(session: Session) -> Self`

  Serve `session` only.

- `pub fn linked(session: Session, dir: PathBuf) -> Self`

  Serve the app whose discovery file is in `dir` while it runs, and
  `session` until it is reached.


<a id="cc_cli-mcp-serve"></a>

### fn `serve`

```rust
pub fn serve(mcp: Mcp, input: impl BufRead, output: impl Write) -> std::io::Result<()>
```

Serve until standard input closes.

<a id="cc_cli-mcp-handle"></a>

### fn `handle`

```rust
pub fn handle(mcp: &mut Mcp, message: Value) -> Option<Value>
```

The reply to one message (none for notifications).

<a id="mod-cc_cli-scaffold"></a>

## `cc_cli::scaffold`

<sub>`crates/cc_cli/src/scaffold.rs`</sub>

`ccad plugins new <folder> <id> [name=…]`: a new plugin's folder with a
command, a button, a setting, translations, an icon, a test and the
type definitions of the `ccad` table for the Lua language server.

**Items:** [`TYPES`](#cc_cli-scaffold-types) · [`files`](#cc_cli-scaffold-files) · [`create`](#cc_cli-scaffold-create)

<a id="cc_cli-scaffold-types"></a>

### const `TYPES`

```rust
pub const TYPES: &str
```

The type definitions of the `ccad` table (LuaLS), copied into
`types/ccad.d.lua`.

<a id="cc_cli-scaffold-files"></a>

### fn `files`

```rust
pub fn files(id: &str, name: &str) -> Vec<(String, String)>
```

The files of a new plugin `id` named `name`: relative path and content.

<a id="cc_cli-scaffold-create"></a>

### fn `create`

```rust
pub fn create(folder: &Path, id: &str, name: Option<&str>) -> Result<PathBuf, String>
```

Make the plugin `id` in `folder/<id>`; refused when the id is invalid,
the name is not 1 to 100 characters on one line, or the folder exists.
Returns the plugin's folder.

{% endraw %}
