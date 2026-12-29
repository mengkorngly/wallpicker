<h1 align="center">Wallpicker 🖼️</h1>

<p align="center">The keyboard-first wallpaper selector for macOS</p>

![Wallpicker](./screenshots/showcase.png)

Press a shortcut from anywhere, flip through your wallpapers in a full-screen
carousel, and press Enter to set one. Wallpicker lives in the menu bar and stays
out of your way.

## Install

Wallpicker needs **macOS 13 Ventura or later** and runs natively on Apple Silicon
and Intel Macs.

1. Download `Wallpicker-<version>.zip` from the
   [latest release](https://github.com/mengkorngly/wallpicker/releases/latest).
2. Unzip it and drag **Wallpicker.app** into your **Applications** folder.
3. Open Wallpicker from Applications.

### Homebrew

```bash
brew trust --cask mengkorngly/tap/wallpicker
brew install --cask mengkorngly/tap/wallpicker
```

Homebrew asks you to trust a cask from a third-party tap before it installs it.
The first launch still shows the "Wallpicker" Not Opened warning; allow it as described below.

### "Wallpicker" Not Opened

Wallpicker is free and not signed with a paid Apple Developer ID, so the first
time you open it macOS says Apple could not verify it. To allow it once:

1. Click **Done** on the warning.
2. Open **System Settings → Privacy & Security**.
3. Scroll down to **Security**, find the message about Wallpicker, and click
   **Open Anyway**.
4. Confirm with your password or Touch ID.

After that, Wallpicker opens normally. If you are comfortable with Terminal, this
does the same thing:

```bash
xattr -dr com.apple.quarantine /Applications/Wallpicker.app
```

## Use

| Key | Action |
|---|---|
| <kbd>⌃</kbd> <kbd>⌥</kbd> <kbd>⌘</kbd> <kbd>W</kbd> | Open the picker (change it in the config) |
| <kbd>←</kbd> <kbd>→</kbd> or <kbd>H</kbd> <kbd>L</kbd> | Previous / next wallpaper |
| <kbd>Return</kbd> | Set the wallpaper on every screen and close |
| <kbd>S</kbd> | Search by file or folder name; <kbd>Esc</kbd> ends the search |
| <kbd>Esc</kbd> or <kbd>Q</kbd> | Close the picker |
| <kbd>⌘</kbd> <kbd>Q</kbd> | Quit Wallpicker |

The menu bar icon has **Open Picker**, **Random Wallpaper**, **Recent Wallpapers**,
**Open Config**, **Reload Config**, **Open Logs**, **Launch at Login**,
**About Wallpicker** and **Quit Wallpicker**.

## Configure

The first launch creates `~/.config/wallpicker/config.toml`. Open it from the
menu bar icon with **Open Config**, edit it, then choose **Reload Config**.

```toml
# Folders to load wallpapers from. Use full paths or start them with ~/
folders = ["~/Pictures"]

# Shortcut that opens the picker, e.g. "ctrl+alt+cmd+w"
hotkey = "ctrl+alt+cmd+w"
```

- **folders**: Wallpicker shows the JPEG, PNG, HEIC and WebP images inside
  each folder and its subfolders. Hidden folders, links to other folders, and
  libraries such as the Photos library are skipped.
- **hotkey**: modifiers `ctrl`, `alt`, `shift` and `cmd`, joined with `+`, then
  one key.

## Files

| What | Where |
|---|---|
| Config | `~/.config/wallpicker/config.toml` |
| Thumbnail cache | `~/Library/Caches/wallpicker/` |
| Logs | `~/Library/Logs/wallpicker/wallpicker.log` |
| Recent wallpapers | `~/Library/Application Support/wallpicker/history.toml` |

To uninstall, quit Wallpicker, turn off **Launch at Login** if you turned it on,
delete `Wallpicker.app`, and remove the four locations above.

## Build from source

You need [Rust](https://rustup.rs) and the Xcode Command Line Tools.

```bash
git clone https://github.com/mengkorngly/wallpicker.git
cd wallpicker
make bundle        # builds target/release/Wallpicker.app for this Mac
open target/release/Wallpicker.app
```

`make dist` builds the universal app and zip that releases use (it needs
`rustup target add x86_64-apple-darwin` once). `make help` lists the other
targets.

## Credits

- Built with [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), the UI framework from Zed.
- The app and menu bar icons use the `image-sparkles` icon from
  [Lucide](https://lucide.dev), licensed under the ISC License. See
  [LICENSE-lucide](LICENSE-lucide).
- Thanks to [vyrx-dev/Wallpapers](https://github.com/vyrx-dev/Wallpapers) for a beautiful collection of wallpapers to pick from.

## License

Wallpicker is released under the [MIT License](LICENSE).
