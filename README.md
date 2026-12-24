# Kolas for Mac

The app of the task manager [Kolas](https://github.com/rus-inozemtsev/kolas). It shows the board of the team in its own window and writes a task down from anywhere. It is built with [Tauri](https://v2.tauri.app). The same board is on the website: <https://kolas.plotno.by>.

## Use

The main window has everything that the website has: teams, the board, tasks, files, invitations and settings. The keys are the same, `?` shows them. The browser is needed only for the sign-in. Downloaded files go to the Downloads folder.

The small window writes a task down. Press `⌃⌥⌘K` in any app, write the task, choose the team and press Return. The window disappears and the previous app gets the focus back. Escape hides the window at any time.

| Key       | Action in the small window            |
| --------- | ------------------------------------- |
| `⌃⌥⌘K`    | Open the window from any app          |
| `↩`, `⌘↩` | Add the task                          |
| `↑`, `↓`  | Choose the team                       |
| `⌘N`      | Return to the entry field             |
| `⇧⌘O`     | Open the board                        |
| `⌘,`      | Settings                              |
| `⇧⌘L`     | Sign in or sign out                   |
| `⌘U`      | Install the update                    |
| `?`, `⌘/` | List of keys                          |
| `Esc`     | Close the settings or hide the window |

The app is in English, Belarusian or Russian: it takes the language of the account, then the choice on the board, then the language of the system. The settings change the global shortcut and the launch at login. The app remembers the size and the place of the windows.

Closing a window does not quit the app: it stays in the Dock and in the menu bar, and the shortcut keeps working. To quit, use the menu.

When the app runs from the disk image, it offers to move itself to Applications. After that it offers to move the disk image to the Trash.

The app signs the user in through the system browser with OAuth and PKCE. The refresh token is in the keychain. The app looks for a new version every hour and when a window gets the focus, and then shows a button that installs it.

The main window opens the website itself. The app gives it a short-lived access token in a cookie that the scripts of the page cannot read, and replaces the token before it expires. Pages outside the board open in the browser. The website can only drag and zoom the window: the commands of the app are closed to it.

## Development

```bash
bun install
bun tauri dev
```

`KOLAS_URL` and `KOLAS_AUTH_URL` set other addresses of the services when the app is built.

`bun icons` generates the icons from the ornament in `scripts/icons.ts`.

## Checks

`bun install` sets up a pre-commit hook that checks the scripts and the window with the tools of Bun and the format of the Rust code. Run the same checks by hand:

```bash
bun run check
```

Run in `src-tauri`:

```bash
cargo clippy --all-targets -- -D warnings && cargo test
```

## Release

The release uses the Developer ID certificate in the login keychain and the variables `APPLE_SIGNING_IDENTITY`, `APPLE_API_ISSUER`, `APPLE_API_KEY`, `APPLE_API_KEY_PATH`, `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` from `~/.tauri/kolas-desktop.env`. The last two sign the updates. Installed apps accept only updates with this key, so keep a copy of it.

1. Change `version` in `package.json` and in `src-tauri/Cargo.toml` and commit it.
2. Run `bun release:build`. It builds, signs and notarizes the app.
3. Run `bun release:publish`. It creates the release on GitHub, and installed apps find it there.

## License

The code is available under the [Apache License 2.0](LICENSE). You may read, change and distribute it if you keep the license and the [NOTICE](NOTICE) file with the link to the original source.
