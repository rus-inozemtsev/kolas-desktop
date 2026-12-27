# Kolas for Mac

**Status: alpha.**

The app of the task manager [Kolas](https://github.com/rus-inozemtsev/kolas). It shows the board of the team in its own window, writes a task down from anywhere and works without a connection. It is built with [Tauri](https://v2.tauri.app). The same board is on the website: <https://kolas.plotno.by>.

## Use

The main window has everything that the website has: teams, the board, tasks, files, and settings. An invitation opens in the browser. The keys are the same, `?` shows them. The browser is needed only for the sign-in. Downloaded files go to the Downloads folder.

The small window writes a task down. Press `⌃⌥⌘K` in any app, write the task, choose the team and press Return. The window disappears and the previous app gets the focus back. Escape hides the window at any time.

| Key       | Action in the small window            |
| --------- | ------------------------------------- |
| `⌃⌥⌘K`    | Open the window from any app          |
| `↩`, `⌘↩` | Add the task                          |
| `↑`, `↓`  | Choose the team                       |
| `⌘N`      | Return to the entry field             |
| `⇧⌘O`     | Open the board                        |
| `⌘,`      | Settings, also on the board           |
| `⇧⌘L`     | Sign in or sign out                   |
| `⌘U`      | Install the update                    |
| `⌥⌘U`     | Hide the message about the update     |
| `?`, `⌘/` | List of keys                          |
| `Esc`     | Close the settings or hide the window |

The app is in English, Belarusian or Russian: it takes the language of the account, then the language of the last launch, then the language of the system. The settings change the global shortcut and the launch at login. The app remembers the size and the place of the windows.

Closing a window does not quit the app: it stays in the Dock and in the menu bar, and the shortcut keeps working. To quit, use the menu.

When the app runs from the disk image, it offers to move itself to Applications. After that it offers to move the disk image to the Trash.

The app signs the user in through the system browser with OAuth and PKCE. The refresh token is in the keychain. The sign-in, the global shortcut and the installation come from [plotno-desktop](https://github.com/rus-inozemtsev/plotno-desktop), which all apps share.

## How it works

- Both windows are inside the app and share one copy of the data on this computer. The copy, the queue of changes and the exchange belong to the library `plotno-sync` in the repository of [Kolas](https://github.com/rus-inozemtsev/kolas).
- The pages open with the scheme `kolas://`. `src-tauri/src/scheme.rs` serves them and passes the requests to `/api` to the service with an access token. The pages never receive the token.
- A task from the small window is saved without a connection and is sent later.
- The sign-out erases the copy.
- Pages outside the board open in the browser. The board can only drag and zoom its window: the commands of the app are closed to it.
- [plotno-updater](https://github.com/rus-inozemtsev/plotno-updater) looks for new versions, shows them in the corner of the window and installs them.

## Development

The board is built from the repository `kolas`, which has to be in the neighboring folder with its packages installed.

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

[PolyForm Strict License 1.0.0](LICENSE) with [additional permissions](ADDITIONAL-PERMISSIONS.md).
