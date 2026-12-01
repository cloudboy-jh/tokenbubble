![TokenBubble](docs/social-preview.png)

Codex and Claude subscription usage in your Windows tray or Mac menu bar.

[Download for Windows and macOS](https://github.com/cloudboy-jh/tokenbubble/releases)

## Install

### Windows

1. Download the **Windows x64** ZIP and extract it to a permanent folder, such as `%LOCALAPPDATA%\Programs\TokenBubble`.
2. Run `tokenbubble.exe`. Click the bubbles icon near the clock, under **Show hidden icons** if needed.
3. Choose **Codex** or **Claude**. TokenBubble reads that CLI's existing Windows sign-in.

The prerelease is unsigned, so Windows may show a SmartScreen warning. Verify the ZIP against the release's `SHA256SUMS.txt`.

### macOS

1. Download the **macOS arm64** ZIP for Apple Silicon, or **macOS x86_64** for Intel. Requires macOS 13 or newer.
2. Extract it and move `TokenBubble.app` to **Applications**.
3. Open the app and click the bubbles icon in the menu bar. Choose **Codex** or **Claude** to read that CLI's existing Mac sign-in.

The Mac build is ad-hoc signed, not notarized by Apple. Verify `SHA256SUMS.txt` first. If macOS blocks it, open **System Settings → Privacy & Security → Open Anyway** after the first launch attempt.

## Use

- On Windows, drag the provider heading to move the open panel. Reopening it places it beside the tray icon again.
- Check session, weekly, and model limits with reset countdowns, plus where each limit is heading at your current pace. **Refresh** fetches a new reading.
- See local activity from the CLIs' own session logs, plus Oh My Pi and Pi sessions that used the same Claude or Codex sign-in: tokens today and over the last 7 days, a per-day chart, and the top models and projects.
- **General:** choose the provider and refresh interval. Windows also supports starting at sign-in; on Mac, add the app through **System Settings → General → Login Items**.
- **Display:** show usage or remaining quota, choose reset formatting, and toggle monetary fields.
- **Source:** inspect the credential location, current plan, freshness, and errors.

Sign in using the provider's CLI on the same computer; TokenBubble does not copy credentials from WSL.

- **Claude:** when the stored sign-in expires, TokenBubble renews it and saves it back to `.credentials.json` (or the Claude Code Keychain entry on Mac), so Claude Code keeps working. You only sign in again if you sign out or Anthropic revokes the login. On Mac, a leftover `~/.claude/.credentials.json` that can't report usage is skipped in favor of the Keychain entry.
- **Codex:** TokenBubble never changes Codex files. When the stored sign-in has expired, it shows the limits Codex last saved to its session logs; running `codex` renews the sign-in.

## Screenshots

Captured from the Windows app. Account details and local paths are hidden; usage values are real readings.

[Codex panel](docs/screenshots/codex.png) · [Claude panel](docs/screenshots/claude.png) · [1280×640 social card](docs/social-preview.png)

<details>
<summary>General settings</summary>

![General settings](docs/screenshots/settings-general.png)

</details>

<details>
<summary>Display settings</summary>

![Display settings](docs/screenshots/settings-display.png)

</details>

<details>
<summary>Source settings</summary>

![Source settings](docs/screenshots/settings-source.png)

</details>

<details>
<summary>About</summary>

![About TokenBubble](docs/screenshots/settings-about.png)

</details>

## Updates

Quit TokenBubble from its tray or menu-bar menu, replace the executable or `.app` with the new release, and launch it again. Updates are manual.

Settings stay in `%APPDATA%\TokenBubble\settings.toml` on Windows, or `~/Library/Application Support/TokenBubble/settings.toml` on Mac.

## Development

With Rust installed, run this in Windows PowerShell or a Mac terminal:

```powershell
cargo dev
```

To build a release ZIP:

```powershell
powershell -ExecutionPolicy Bypass -File tools/package-windows.ps1
```

On macOS, build an app ZIP with:

```sh
bash tools/package-macos.sh
```
