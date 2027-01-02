# tweakterm

English | [한국어](README.ko.md)

A Windows terminal that can hide rows at the top and bottom and lets you change its colors, fonts and background. It is written in Rust and runs as a single program file.

## Install

For 64-bit Windows 10 and 11. Paste this line into PowerShell. It downloads the latest version, checks that the file is intact, and registers it for `tw` in `Win+R` and for the Start menu. Use the same command to update.

```
irm https://raw.githubusercontent.com/SungWoon/tweakterm/main/scripts/install.ps1 | iex
```

You can read what it runs in [`scripts/install.ps1`](scripts/install.ps1). The program is installed in `%LOCALAPPDATA%\Programs\tweakterm` and needs no administrator rights.

### Manual download

Download `tweakterm.exe` from [Releases](https://github.com/SungWoon/tweakterm/releases/latest) and run it. It works without being registered. The file is not code signed, so Windows may warn you the first time you open a copy downloaded with a browser. Choose `More info` > `Run anyway`, or unblock the file in the download folder:

```
Unblock-File .\tweakterm.exe
```

To check that the file is intact, compare the result of `Get-FileHash tweakterm.exe` with `SHA256SUMS.txt` of the release. To register it for `tw` and the Start menu, run this in the download folder. It copies the program to the install folder, so you can delete the download afterwards.

```
.\tweakterm.exe --register
```

`--unregister` removes the registration and leaves the copied file in place.

## Command line options

| Option | Meaning |
| --- | --- |
| `--profile`, `-p` | Name of the profile to run |
| `--cwd` | Opens a tab in this folder. When tabs are restored and one of them matches, that tab is selected instead |
| `--default-cwd` | Start folder when there are no tabs to restore |
| `--config` | Uses another config file |
| `--register`, `--unregister` | Adds or removes `tw` and the Start menu entry |

## Tabs

Tabs are shown in the title bar.

- **Open:** `+` opens a tab with the profile of the current tab, and `▾` lets you pick a profile. To always open the same profile with `+`, choose it in `Profiles` > `Profile for new tabs` (`newTabProfile`).
- **Close:** Click a tab with the middle button or click `×`. Closing the last tab closes the window.
- **Move and rename:** Drag a tab to move it. Double-click its name to rename it; an empty name brings back the title set by the program. Emoji are left out of tab names, and the window title is always `tweakterm`.
- **Restore:** When you close the window and open it again, the order, names, profiles and folders of the tabs come back, and their programs start anew. Turn this off with `behavior.restoreTabs`. Tabs that you close one by one or end with `exit` are not restored.
- **Icons:** A tab shows the icon of its program. To change it, set `icon` of the profile to the path of an `.ico`, `.png`, `.jpg` or `.exe` file.

Colors, background, opacity and row hiding follow the profile of the selected tab. Hiding the title bar hides the tabs too, but the shortcuts still switch between them.

## Find and links

`Ctrl+Shift+F` finds text in past output. `Enter` goes up and `Shift+Enter` goes down. In programs that use the whole screen, such as `claude`, only the visible screen is searched.

Hold `Ctrl` and click a URL to open it in the browser, or a file path such as `src/main/index.js:42` to open that line in VS Code. Only files that exist become links. Relative paths are looked up from the folder in the nearest prompt above.

In programs that use the mouse, hold `Shift` and drag to select text.

## Notifications

Off by default. Turn them on in `Behavior` > `Notify when work is done` (`behavior.notifications`). When `claude` finishes an answer or waits for approval in a tab you are not looking at, the tab gets an orange dot and the taskbar icon flashes. Other programs can do the same by sending a bell (`\a`) or `OSC 9`.

## Settings

Open the settings with the gear in the title bar or `Ctrl+,`. Changes are saved to `config.json` and apply to open windows at once. `env` is not on the settings screen, so edit it in the file.

`%USERPROFILE%\.tweakterm\config.json` is created on the first run. Saving the file also updates open windows at once. Invalid values are reported at the bottom right of the window, and the defaults are used instead.

The app is in English, or in Korean on a Korean Windows. Choose `auto` (same as Windows), `en` or `ko` in `Behavior` > `Language / 언어` (`behavior.language`). Error messages are always in English.

`appearance` applies to all profiles, and values in `profiles.<name>.appearance` take precedence.

`cols` and `rows` of `window` set the window size in characters and rows, not counting hidden rows. New windows open at this size, and changing it resizes open windows.

| Key | Meaning |
| --- | --- |
| `hideTop`, `hideBottom` | Number of rows to hide at the top and bottom |
| `autoHide` | Hides what is below the input box, from the first border (`───`) under the cursor to the end of the screen. Made for the status lines of `claude`. Everything is shown when a menu is open and there is no cursor, or when there are more than 6 rows to hide. Screens without a border follow `hideBottom` |
| `autoHideKeep` | Rows to keep when hiding automatically (0 to 5). With 1, the bottom border of the input box stays visible |
| `revealCursor` | Never hides the row with the cursor. At the bottom, rows are hidden only below the cursor. At the top, rows are shown from the cursor on while it is among the hidden ones |
| `titleBar` | Shows the title bar. When it is hidden, drag the top edge of the window to move it |
| `padding` | Inner padding (px) |
| `opacity` | Opacity of the whole window (0.2 to 1) |
| `backgroundImage`, `backgroundImageOpacity` | Path and opacity of the background image |
| `fontFamily`, `fontSize`, `lineHeight` | Font. `Monoplex KR` (default) and `D2Coding` are included and need not be installed |
| `cursorStyle`, `cursorBlink` | Cursor shape (`bar`, `block`, `underline`) and blinking |
| `scrollback` | Number of rows you can scroll back |
| `colorScheme` | Name of a color scheme in `colorSchemes` |

`command`, `cwd`, `icon` and `backgroundImage` may contain environment variables such as `%USERPROFILE%`.

On the settings screen, write the arguments of a profile on one line, separated by spaces. Put arguments that contain spaces in `"`.

## Shortcuts

Change them in `keys`. Keys other than letters and digits use their [KeyboardEvent.code](https://developer.mozilla.org/docs/Web/API/UI_Events/Keyboard_event_code_values) names, such as `Comma`, `F11` and `ArrowUp`.

| Default | Action |
| --- | --- |
| `Ctrl+Shift+T` | New tab (same as `+`) |
| `Ctrl+Shift+W` | Close the tab |
| `Ctrl+Tab`, `Ctrl+Shift+Tab` | Next or previous tab |
| `Ctrl+Shift+R` | Rename the current tab |
| `Ctrl+Shift+PageUp`, `Ctrl+Shift+PageDown` | Move the current tab left or right |
| `Ctrl+Shift+F` | Find in output |
| `Ctrl+Shift+H` | Turn row hiding on or off for the current tab |
| `Ctrl+Shift+B` | Show or hide the title bar |
| `Ctrl+Shift+M` | Minimize the window |
| `Ctrl+Alt+U`, `Ctrl+Alt+I` | Move the window to the top left or top right corner, keeping its size |
| `Ctrl+Alt+J`, `Ctrl+Alt+K` | Move the window to the bottom left or bottom right corner |
| `Ctrl+Alt+C` | Move the window to the center of the screen |
| `Ctrl+Alt+M` | Move the window to the same place on the next monitor |
| `Ctrl+Shift+N` | New window with the same profile |
| `Ctrl+,` | Open or close the settings |
| `Ctrl+Shift+,` | Open the config file |
| `Ctrl+Shift+C`, or `Ctrl+C` with a selection | Copy |
| `Ctrl+V` | Paste |

## Not supported

- Ligatures
- Emoji made of several characters

## Contact

Questions and bug reports are welcome in [Issues](https://github.com/SungWoon/tweakterm/issues).

## Build

You need Rust (MSVC) and the Visual Studio C++ build tools.

```
cargo build --release
cargo test
pwsh scripts\release.ps1
```

`scripts\release.ps1` puts the files for a release in `target\dist`.

The earlier version made with Electron is on the [`electron`](https://github.com/SungWoon/tweakterm/tree/electron) branch.

## Code layout

- `config.rs` reads and checks the config, `options.rs` the command line options
- `view.rs` window and input, `draw.rs` drawing, `strip.rs` title bar layout
- `language.rs` language of the texts in the app
- `settings.rs` contents and layout of the settings screen, `draw_settings.rs` its drawing
- `font.rs` fonts, `picture.rs` background image and icons, `win32.rs` registration and dialogs
- `lines.rs` joining and searching wrapped output, `links.rs` finding URLs and paths
- `tab.rs` one tab, `session.rs` ConPTY process, `crop.rs` row hiding
- `place.rs` window positions
- `tabs.rs` order and saving of tabs, `title.rs` titles and prompts

## License

[MIT](LICENSE). The included fonts are under the SIL OFL 1.1; their licenses are in the folders of `assets/fonts`.
