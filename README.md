# Chronos Chapters

[日本語の使い方](README.ja.md)

Chronos Chapters is a Windows video player for reviewing long recordings, including OBS recordings that are still being written. This edition adds named chapters and a chapter-based seek range to Chronos.

## Install on Windows

Download either package from [Releases](https://github.com/vaac/Chronos-Chapters/releases).

- **Installer** — Run `Chronos-Chapters-Setup-x64.exe` and choose the current user or all users. Installing for all users requires administrator approval.
- **Portable ZIP** — Extract `Chronos-Chapters-Portable-x64.zip` and run `Chronos-Chapters.exe`. Settings and logs are stored in the `data` folder next to the executable.

Chronos Chapters is based on [Chronos by cielo-h](https://github.com/cielo-h/Chronos).

To switch to English, open **設定** in the top bar and select **English** under **Language / 言語**. The app remembers your choice.

## Manage chapters

1. Open a local recording and move to the position you want to mark.
2. In the top bar, choose **Chapters → Add Chapter**, or press **C**.
3. Open **Chapter List** from the same menu or use the bottom **Chapters** button. Use **Page Up** and **Page Down** to navigate between chapters.
4. In **Chapter List**, choose **Set Start** beside a chapter to make it the start of the seek bar. Press **R** or use **Chapter-based Seek Range** to toggle the range.

Chronos stores chapters in a sidecar file next to the recording. For example, `recording.mkv` uses `recording.mkv.chapters.json`. Keep the two files together when moving the recording. Chapter management needs write access to the recording folder. The standard marker shortcut remains available, and chapter shortcuts can be customized in **Settings**.

Chapter management works while a local recording is open, including growing MKV and MPEG-TS files. The seekable end depends on the media container and how much data the recorder has written.

## Choose a cursor

Choose **Settings** in the top bar and find **Cursor Mode**. **System Cursor** uses the Windows pointer and is the default. **Software Cursor** draws the pointer in the Chronos window for capture setups that need it in the app image. Switching takes effect immediately. For OBS, check the selected capture source's cursor setting so you capture the pointer once.

## Chapter shortcuts and seek start

The bottom chapter controls open the list, save a chapter, and move to the previous or next chapter. Select a chapter name in the list, then use **Set Chapter Start**, or use **Set Start** on that row. The active chapter has a **Seek Start** badge.

**Set Current Start** starts the seek range at the current playback position, including when paused. An existing chapter at the same millisecond takes precedence. Other positions are temporary and do not create chapters. **Seek Range** disables or restores the last start for the open file. Enable **Hide chapters before seek start** in Settings to hide earlier chapters from the list while the range is active.

## Customize seek buttons and shortcuts

Open **Settings → Seek Buttons** to add a positive number of seconds, such as `2.5`, and select which directions to show for each preset. Custom presets can be removed. For a button with both directions enabled, left-click seeks backward and right-click seeks forward. Use **Show frame button (f)** to show or hide the single-frame button.

In **Settings → Keybinds**, select **Change**, hold any Ctrl, Alt, or Shift keys, and then press the final key. Chronos Chapters records left and right modifiers separately. Press **Esc** to cancel.

## Watch in fullscreen

Double-click the video or press **F11** to toggle fullscreen. **Esc** returns to the normal window. In **Settings → Fullscreen**, choose which controls to show. Right-click the video and choose **Settings** to open it while fullscreen.

## Build from source

Use Windows x64 with Rust (MSVC toolchain), Visual Studio C++ Build Tools, LLVM and 7-Zip. The Windows workflow installs the same dependencies for CI.

```powershell
pwsh -File packaging/get-windows-dependencies.ps1
cargo build --release --locked
```

The executable is `target\release\Chronos-Chapters.exe`. To assemble an installer with Inno Setup, run:

```powershell
pwsh -File packaging/package-windows.ps1 -Compiler 'C:\Program Files (x86)\Inno Setup 6\ISCC.exe'
```

The installer is written to `target\windows-package\Chronos-Chapters-Setup-x64.exe`.
