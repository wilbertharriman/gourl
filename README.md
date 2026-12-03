# gourl

A minimal, local personal `go`-link URL shortener built as a single native Rust + Axum binary and triggered directly from Chrome's address bar (`go <alias>`).

## How It Works

1. `gourl` runs natively on macOS, listening on `127.0.0.1:18080`.
2. Chrome is configured with a custom Site Search shortcut `go` → `http://localhost:18080/%s`.
3. Typing `go gh` in Chrome sends a request to `http://localhost:18080/gh`:
   - If `gh` exists, `gourl` responds with a `302 Found` redirect to the registered URL.
   - If `gh` does not exist, `gourl` redirects to `/?create=gh` with a pre-filled form so you can register it on the fly and immediately land on the target URL.
4. Links are persisted as plain `alias -> url` pairs in a human-readable text file on your Mac using [`keyvalsto`](https://github.com/wilbertharriman/keyvalsto). Edits and deletions are done directly in that text file.

---

## Design Decisions

### Link Model & Validation
- **Static named aliases only**: No parameterized templates or auto-generated random short codes.
- **Alias format**: Case-insensitive flat slugs matching `[a-z0-9-_]` (trimmed and lowercased; no slashes). Because valid aliases cannot contain `/`, multi-segment internal routes under `/_/` can never collide with any user alias.
- **Target URL normalization & validation**:
  - Only `http://` and `https://` schemes are allowed.
  - If no scheme is provided (e.g. `github.com/rust-lang/rust`), `https://` is prepended automatically.
  - Newlines and control characters are rejected to prevent HTML injection and backing-file corruption.
- **Redirect caching**: Always return `302 Found` with `Cache-Control: no-store` (never `301`) so Chrome does not permanently cache stale targets if you later edit a link in the backing file.

### Routes & Web UI
Pure server-rendered HTML forms—no JavaScript build step and no separate JSON API. Updating and deleting links via the Web UI is intentionally unsupported; the Web UI exists to register missing aliases on the fly and view what is currently registered.

| Route | Behavior |
| --- | --- |
| `GET /:alias` | Normalizes and looks up `alias`. Returns `302 Found` (`Cache-Control: no-store`) to the target URL if found, or redirects to `/?create=<alias>` if not found. |
| `GET /` | Renders the minimal Create form (pre-filled when `?create=` is present) along with a read-only list of existing aliases. |
| `POST /_/create` | Registers a new alias. Rejects duplicates and invalid inputs with an inline error. On success, responds with `302 Found` straight to the newly registered target URL. |

### Storage & Persistence (`keyvalsto`)
- Embedded directly as a Rust crate dependency from [`https://github.com/wilbertharriman/keyvalsto`](https://github.com/wilbertharriman/keyvalsto).
- Stores plain `alias -> url` pairs only (no extra JSON metadata encoded in values) to keep the backing text file genuinely human-readable.
- Stored locally at `~/.local/share/gourl/links.txt` by default (configurable via `DATA_PATH`).
- **Loaded on startup**: `keyvalsto` loads the backing file when the server starts (no file watching or live reloading). Manual edits or deletions made directly to the text file take effect on the next restart.

### Security & Networking
- **Loopback-only binding**: Listens strictly on `127.0.0.1` (not `0.0.0.0`) so other devices on your local network cannot access or add links.
- **Quieter port**: Defaults to `18080` instead of `8080` to avoid collisions with other local dev servers.
- **Localhost CSRF protection**: `POST` handlers verify `Sec-Fetch-Site` / `Origin` headers to block cross-site form submissions from untrusted web pages.

---

## Configuration

| Environment Variable | Default | Description |
| --- | --- | --- |
| `PORT` | `18080` | TCP port the HTTP server listens on (`127.0.0.1:$PORT`). |
| `DATA_PATH` | `~/.local/share/gourl/links.txt` | Path to the `keyvalsto` backing file. |

---

## Build & Run Locally

Build and install the release binary to `~/.cargo/bin/gourl`:

```sh
cargo install --path .
```

Run directly in the foreground:

```sh
gourl
```

### Optional: Auto-Start on Login with `launchd` (macOS)

To keep `gourl` running automatically in the background across reboots, create `~/Library/LaunchAgents/com.gourl.plist` (replace `<your-username>` with your macOS username):

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN"
  "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>com.gourl</string>
  <key>ProgramArguments</key>
  <array>
    <string>/Users/&lt;your-username&gt;/.cargo/bin/gourl</string>
  </array>
  <key>EnvironmentVariables</key>
  <dict>
    <key>PORT</key>
    <string>18080</string>
    <key>DATA_PATH</key>
    <string>/Users/&lt;your-username&gt;/.local/share/gourl/links.txt</string>
  </dict>
  <key>RunAtLoad</key>
  <true/>
  <key>KeepAlive</key>
  <true/>
  <key>StandardOutPath</key>
  <string>/tmp/gourl.log</string>
  <key>StandardErrorPath</key>
  <string>/tmp/gourl.err.log</string>
</dict>
</plist>
```

Manage the background service with `launchctl`:

```sh
# Load and start
launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/com.gourl.plist

# Restart (e.g. after editing links.txt or rebuilding with `cargo install --path .`)
launchctl kickstart -k gui/$(id -u)/com.gourl

# Stop and unload
launchctl bootout gui/$(id -u)/com.gourl
```

To edit or delete an existing link, edit `~/.local/share/gourl/links.txt` directly and restart `gourl` for the changes to take effect.

---

## Chrome Setup

1. Open `chrome://settings/searchEngines` in Chrome.
2. Under **Site search**, click **Add**.
3. Fill in:
   - **Name**: `gourl`
   - **Shortcut**: `go`
   - **URL with `%s` in place of query**: `http://localhost:18080/%s`
4. Click **Add**.

Now type `go` + Space (or Tab) + `<alias>` in the Chrome address bar:
- `go gh` → redirects immediately if registered, or opens the pre-filled Create form if not.
- Visit `http://localhost:18080/` directly to view all registered aliases or add a new one.

---

## Implementation Checklist & Watch-Outs

- [ ] **Verify `keyvalsto` value delimiter handling**: Target URLs always contain `:` (`https://...`) and often contain `=` (`?foo=bar`); confirm `keyvalsto` parses and serializes these safely.
- [ ] **First-run initialization**: Create the parent directory for `DATA_PATH` if needed and handle a missing or empty backing file cleanly on startup.
- [ ] **Update server binding**: Listen on `127.0.0.1:$PORT` (default `18080`) instead of `0.0.0.0:80`.
- [ ] **Implement Axum handlers**: `GET /`, `GET /:alias`, `POST /_/create`, `Sec-Fetch-Site` / `Origin` CSRF check, and `keyvalsto` store integration.
- [ ] **Clean up container files**: Remove unused `Dockerfile` and `.dockerignore` once committed to native execution.
