<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="static/logo-mark-light.svg" />
    <img src="static/logo-mark-dark.svg" width="96" alt="Typserif Desktop icon" />
  </picture>
</p>

# Typserif Desktop

[![Version](https://img.shields.io/badge/version-2.5.3-blue.svg)](https://github.com/sudotea/typserif-desktop.git)
[![License](https://img.shields.io/badge/license-Apache_2.0-green.svg)](LICENSE)
[![Typst Version](https://img.shields.io/badge/Typst-0.15.1-239dad?logo=typst&logoColor=white)](https://typst.app/)
[![Rust](https://img.shields.io/badge/Rust-1.82+-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)](https://tauri.app/)
[![SvelteKit](https://img.shields.io/badge/SvelteKit-5-ff3e00?logo=svelte)](https://kit.svelte.dev/)
[![Tailwind CSS](https://img.shields.io/badge/Tailwind_CSS-06B6D4?logo=tailwindcss&logoColor=white)](https://tailwindcss.com/)
[![SQLite](https://img.shields.io/badge/SQLite-003B57?logo=sqlite&logoColor=white)](https://www.sqlite.org/)
[![Discord](https://img.shields.io/badge/Discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/gRsKdTYj7A)

A desktop editor for Typst. Your documents stay as plain files on your own drive, and can optionally sync to a [Typserif](https://github.com/sudotea/Typserif.git) server so the same notes open on any device.

Questions and ideas are welcome on the [Typserif Discord](https://discord.gg/gRsKdTYj7A).

The Typst compiler, the `tinymist` language server and `pandoc` are built into the app, so there is nothing extra to install to write, check and export documents.

## Install

Packages are attached to each [release](https://github.com/sudotea/typserif-desktop/releases). Set the version you want first:

```bash
VERSION=2.5.3
BASE=https://github.com/sudotea/typserif-desktop/releases/download/v$VERSION
```

### Windows

Download and run `typserif-desktop_${VERSION}_x64-setup.exe`, or `typserif-desktop_${VERSION}_x64_en-US.msi` for managed installs. The installer can install for the current user or the whole machine, and installs the WebView2 runtime if it is missing.

### macOS

Download `typserif-desktop_${VERSION}_aarch64.dmg` for Apple Silicon or `typserif-desktop_${VERSION}_x64.dmg` for Intel Macs, open it and drag the app into **Applications**. macOS 10.15 or newer is required. The app is not signed yet, so see [Platform notes](#platform-notes) for opening it the first time.

### Debian and Ubuntu

```bash
curl -LO "$BASE/typserif-desktop_${VERSION}_amd64.deb"
sudo apt install "./typserif-desktop_${VERSION}_amd64.deb"
```

Installing with `apt` rather than `dpkg -i` pulls in `libwebkit2gtk-4.1-0`, `libgtk-3-0`, `libssl3` and `xdg-utils` for you. Debian 12 or Ubuntu 22.04 and newer carry a new enough WebKit.

Remove it with `sudo apt remove typserif-desktop`.

### Fedora

```bash
curl -LO "$BASE/typserif-desktop-${VERSION}-1.x86_64.rpm"
sudo dnf install "./typserif-desktop-${VERSION}-1.x86_64.rpm"
```

`dnf` installs WebKitGTK 4.1, GTK 3, OpenSSL 3 and `xdg-utils` for you. The package requires them by library name, so it also installs with `zypper` on openSUSE.

Remove it with `sudo dnf remove typserif-desktop`.

### Arch

```bash
curl -LO "$BASE/typserif-desktop-${VERSION}-1-x86_64.pkg.tar.zst"
sudo pacman -U "typserif-desktop-${VERSION}-1-x86_64.pkg.tar.zst"
```

Remove it with `sudo pacman -R typserif-desktop`.

`pacman` installs `webkit2gtk-4.1`, `gtk3`, `openssl`, `xdg-utils`, `pandoc-cli` and `tinymist` from the Arch repositories.

There is no AUR package; the `.pkg.tar.zst` above is attached to each release directly. Prefer it over the AppImage on Arch specifically — a [known WebKitGTK issue](https://bugs.webkit.org/show_bug.cgi?id=280239) on Wayland crashes the AppImage build (`Could not create default EGL display`) against Arch's current webkit2gtk version. The native package links against your system's webkit2gtk instead, which avoids it.

The AppImage runs on any distribution, so it also works as a fallback on Debian or Fedora — and on Arch too, but may hit the WebKitGTK/EGL crash described above there. Building from source is covered under [Development](#development).

## Features

- **Local first**: Every document is an ordinary file in a folder you choose, and the app works without an account.
- **Live preview**: Pages update as you type. Click the preview to jump to its source, write directly on the pages, or move the preview to its own window.
- **Editor**: Autocompletion, go to definition, renaming of labels and citation keys, inline errors, a formatting toolbar and `/` commands, with the bundled `tinymist` language server.
- **LaTeX**: Basic LaTeX works out of the box through [MiTeX](https://github.com/mitex-rs/mitex). For packages, `\input` and bibliographies, download [Tectonic](https://tectonic-typesetting.github.io) in **Settings → System**. On Windows and macOS, only open LaTeX files you trust. See [Security](#security).
- **Markdown, CSV and Excel**: Edit Markdown with a live preview, and turn data files into tables.
- **Drawings**: Sketch with Excalidraw and use a drawing in a document in the same folder with `#image("Drawing-name.svg")`.
- **PDF editor**: Highlight, draw, type and add notes on any PDF, saved as annotations that other PDF apps show.
- **Search**: Find files, headings and text inside documents with `Ctrl+P` and `Ctrl+F`, and organize them with tags and stars.
- **Sync**: Mirror your Typserif drive into a folder in both directions, with a conflict resolver, extra folders and several accounts. Turn it on in **Settings → Account**. See [Sync](#sync).
- **Working together**: Edit cloud documents live with comments, suggestions, version history, sharing and team spaces.
- **History on this device**: Compare and restore earlier versions of your text files without an account. Versions without a name are removed after 90 days.
- **Import and export**: Bring in Word, Notion, LaTeX, Markdown, HTML and ZIP files, and export to PDF, PDF/A, PNG, SVG, HTML, Word and more, or one PDF for each row of a CSV file.
- **Templates and packages**: Start from any Typst Universe template, and use packages from your server or your own [local packages](#local-packages).
- **Citations**: Add references from a DOI, arXiv or PubMed ID, and sync Zotero libraries. See [Citations](#citations).
- **Git**: Link a project to a repository on GitHub, GitLab or any other Git server. See [Git](#git).
- **Presenting**: Show full-screen slides with drawing tools and a speaker view with notes. See [Presenting](#presenting).
- **Backup**: Save your workspace, fonts, references and Typserif account in one ZIP from **Settings → Files**.

## Storage

By default the workspace lives at `~/typst` (for example, `/home/blob/typst`). Change it in Settings.

Inside the workspace:

| Path | Contents |
|---|---|
| `<workspace>/` | Your folders, projects, and documents. |
| `<workspace>/.assets/` | Shared images and fonts available to every project. |
| `<project>/.typst-desktop.json` | Marks a folder as a project when it has no `typst.toml`, such as a LaTeX project. |

Application data (settings, sync state, Git links, the thumbnail cache, earlier versions of your files, and the last preview of up to 30 documents) is kept in a SQLite database in the platform's app-data directory. The documents in your workspace stay ordinary files.

Sign-in keys, Git tokens and the Zotero key are kept in the system keychain: Keychain on macOS, Credential Manager on Windows, and the Secret Service, such as GNOME Keyring or KWallet, on Linux. Keys saved by an older version move there when the app starts. Without a keychain they stay in the database, which only your user account can read. If you go back to an older version of the app after the move, sign in and add your tokens again.

Packages installed in the `@local` namespace live in the standard Typst package folder, shared with the Typst CLI and tinymist:

| Platform | Folder |
|---|---|
| Linux | `~/.local/share/typst/packages/local/` |
| macOS | `~/Library/Application Support/typst/packages/local/` |
| Windows | `%APPDATA%\typst\packages\local\` |

## Settings

| Section | Contents |
|---|---|
| Files | Workspace folder and autosave delay. |
| Appearance | Light, dark or system mode, color theme, custom themes made in Typserif, and accent color. |
| Editor | Word wrap, indent size, closing brackets, tabs, preview sync, error bar, font, font size, spell checking, line numbers, minimap and minimap size. |
| Accessibility | Text size, reduced motion and high contrast. |
| Account | Typserif server, sign in and out, automatic sync interval. |
| Citations | Connect or disconnect Zotero with an API key. |
| Snippets | Create and change your snippets and your teams' snippets. |
| Public links | See, copy, rename and remove your public links. |
| Git | Connect accounts for GitHub, GitLab and other Git servers, and manage the Typserif Desktop SSH key. |
| System | Tray icon, launch at login and the optional Tectonic download for full LaTeX. |
| Language Server | Status of the bundled `tinymist` language server. |
| Hotkeys | View and change keyboard shortcuts. |
| About | Version, Typst version, license, and links to the official Typst site. |

## Fonts and Images

Fonts and images work the same way as in Typserif. A file is available to the compiler by its name.

### Fonts

The **Fonts** page in the sidebar holds fonts for every document and project on this device. Add `.ttf`, `.otf`, `.ttc` or `.otc` files there, or search Google Fonts and add a whole family with one click, no account needed. When signed in, you can also download the fonts of your account and teams from Typserif and add Google Fonts to them.

For a single project, import font files through **Assets**, or place them in a folder beside your document. Typserif Desktop reads the family name embedded in the file and registers every weight and style under it.

```typst
#set text(font: "JetBrains Mono")
```

The toolbar's font dropdown lists every family available to the open document, including the fonts bundled with the app. If a family is not listed, it has not been picked up, and the name in your document will not resolve.

### Images

Reference an image by its file name:

```typst
#image("logo.png", width: 50%)
```

Images in the shared asset library are available to every project. Images inside a project folder are available to that project and override an asset of the same name.

## Citations

Open **Citations** from the Insert group of the editor toolbar.

- **Add reference**: Paste a DOI, arXiv ID, PubMed ID (PMID), PMC ID or Semantic Scholar paper ID, or a link to any of them, pick a bibliography file or name a new one, then **Look up** and **Add to** the file. Files ending in `.bib` get BibTeX entries and `.yml` or `.yaml` files get Hayagriva entries. **Insert citation** puts `@key`, or `\cite{key}` in a LaTeX file, at the cursor.
- **Library**: Search the reference library on this device, and when signed in your Typserif and team libraries, and **Cite** a reference. It is added to the bibliography file and cited at the cursor. References already in the file are skipped.
- **Zotero**: Connect Zotero once in **Settings → Citations** with a read-only API key from zotero.org. The key is stored in the system [keychain](#storage). In the **Zotero** tab, pick a library, an optional collection and a file, then **Sync to** it. The refresh button updates the file later. Syncing replaces the whole file, so keep your own entries in a separate one.

The **References** page in the sidebar manages a library kept on this device, which works without an account, and, when signed in, the same libraries as the web: collections, search, editing, adding by DOI, arXiv or PubMed, importing BibTeX, RIS or CSL JSON files, and exporting a `.bib` file.

Bibliography files are ordinary files in the project or next to a single document, so they sync to Typserif like any other file. Lookups contact doi.org, with api.crossref.org as a fallback, api.ncbi.nlm.nih.gov for PubMed and PMC, and api.semanticscholar.org. Zotero sync contacts api.zotero.org.

## Cloud Workspace

Cloud features are optional. Without an account the app is entirely local.

1. Open **Settings**, go to **Account**, enter your Typserif server URL, and click **Open sign-in page**. Sign in to Typserif in your browser, copy the one-time key it shows, paste it into the app and click **Connect**. The app warns you when the address starts with `http://` and is not this computer, because others on the network could read your sign-in and documents.
2. Switch the file viewer to **Cloud**.

The cloud view has two places to look. **Home** shows your folders, documents, projects, and uploaded images and fonts. **Shared with me** shows everything other people have shared with you, along with the role you were given.

| Item | Action |
|---|---|
| Document | Download to this device, then Open to edit it. |
| Space | Download as a local project, then Open. |
| Image or font | Download into your shared asset library. |

Cards show whether an item is on this device and whether it has local changes waiting to go up. Downloaded documents are managed from the cloud view rather than appearing a second time under Local.

To publish a local project, choose **Upload to cloud** on it in the Local view. That creates a Space from its contents.

Deleting a cloud item from the app moves it to the Typserif trash, where it can be restored from the web drive until the server removes it for good.

### Sync

Cloud files sync in two ways:

- **Live**: When you open a cloud document or project file while online, the editor joins the same live session as the web editor. Changes appear on both sides as you type and are saved to your drive in the background.
- **Background**: When a live session is not available, the app syncs the whole document or project. It syncs when you open it, a few seconds after each save, whenever the server reports a change, and on the timer set in **Settings**. Sync pulls before it pushes.

To edit synced files in another editor, turn on **Settings > Account > Sync changes from other apps**. While the app is running, it then watches every linked project and document, uploads changes a few seconds after they are saved, and downloads cloud changes for all of them. Projects with conflicts wait until you open them. Files deleted outside the app stay in the cloud until you open and sync the project. The file open in a live session is not updated from disk, so edit it in one place at a time. An empty project folder never syncs, in case its drive is disconnected.

Use **Sync** in the editor to run a sync by hand.

Viewer access is read-only: a document shared with the viewer role can be downloaded and read, but pushing changes back is refused.

### Comments, suggestions and history

When a cloud document or project is open with live collaboration, the bar above the editor shows who is editing, the **Editing** or **Suggesting** mode, and buttons for comments, saving a version and version history.

- Select text and press `Ctrl+Alt+M`, or use the comment button, to comment on it. Hover over highlighted text to preview a comment, and click it to open the thread, reply or resolve it.
- In **Suggesting** mode your edits become suggestions. Owners and editors accept or reject them from the **Suggestions** tab. People shared a document with the suggester role are always in suggesting mode.
- **Version history** works for documents and whole projects. For a project, pick a file to see what changed in it. Restoring a project syncs your local changes first. It lists every version with who edited and when. Compare a version with the one before it or with the current document, as text or as pages, name it, or restore it.

These features need a Typserif server that supports them. Versions are also saved automatically when you leave a document after editing it.

### Conflicts

When a file changed both locally and in the cloud, a three-way merge is attempted against the version last synced. If the merge cannot be resolved automatically, a conflict resolver opens where you can keep either version or edit the merged result. Binary files cannot be merged and keep the cloud version. Automatic sync pauses while conflicts are unresolved.

## Templates

Choose **New** in the sidebar, or **New document > From template**, to start from any template on [Typst Universe](https://typst.app/universe). The new document or project is created in the folder you were last browsing. Search by name or filter by type, pick a template, give it a name, and optionally list the authors to fill in. Single-file templates become a document, and the rest become a project. Each template is downloaded only when you use it.

## Local Packages

Any Typst project with a `typst.toml` can be installed as a package in the `@local` namespace. Right-click a project and choose **Install as @local package**. The project is copied into the standard Typst package folder, so other documents, the Typst CLI and tinymist can import it:

```typst
#import "@local/my-project:0.1.0": *
```

The name, version and entrypoint come from the project's `typst.toml`. Installing the same version again replaces it, and installed versions can be removed from the same dialog.

The **Packages** section in the sidebar lists every package in the `@local` namespace on this computer, including ones installed outside Typserif Desktop. Each package shows its description, authors, license and import line, and each version can be opened in its folder or removed.

## Git

Any project can be linked to a folder in a Git repository. Right-click a project and choose **Git sync**, or click **Git** in the editor header. Enter the repository address, branch and an optional folder, check the repository, and link it. To start a new project from a repository, choose **New document > From Git**.

Only document sources, bibliographies, images and fonts are synced. Everything else stays in the repository untouched, so large repositories are fine. Paths can also be excluded, such as `data/` or `*.csv`.

- **Pull** downloads new commits. When a file changed both locally and in the repository, you choose which version to keep.
- **Commit and push** sends the selected local changes as one commit. Pull first if the repository has new commits.

| Server | Address | Sign in with | Needs installed |
| --- | --- | --- | --- |
| GitHub, GitHub Enterprise | `https://` | Access token | Nothing |
| GitLab, self-hosted GitLab | `https://` | Access token | Nothing |
| Gitea, Forgejo, Codeberg, Bitbucket and others | `https://` | User name and access token | Git |
| Any server over SSH | `git@host:owner/repository.git` or `ssh://` | SSH key | Git and OpenSSH |

The server type is detected from the address. Pick GitHub or GitLab yourself for your own GitHub Enterprise or GitLab server.

Private repositories and pushing need an access token with read and write access to the repository. Add a token to a single link, or connect an account in **Settings > Git** to use it for every link to that server. Tokens are stored in the system [keychain](#storage).

SSH links use the keys, agent and SSH configuration of this computer. A key with a passphrase has to be in your SSH agent. You can also create a separate Typserif Desktop key in **Settings > Git** and add it to your Git server. Before linking, the app shows the fingerprint of the server key and asks you to trust it. If the server later uses another key, syncing stops until you check it again in the link settings.

Commits to other Git servers and over SSH use the name and email from your Git configuration.

## Presenting

Choose **Present** in the editor header.

- **Present** shows the slides full screen in the main window. Use the arrow keys or Space to move, `G` for all slides, `L`, `P`, `H` and `E` for the laser, pen, highlighter and eraser, and `C` to clear drawings. Press `Esc` to leave full screen and **Exit** to stop.
- **Speaker view** opens the slides in a second window for the audience. Drag it to the projector and click **Full screen**. The main window shows the current and next slide, your notes and a timer. Press `B` to black out the audience screen and `F` to freeze it.

Speaker notes come from [Touying](https://touying-typ.github.io/) `#speaker-note[...]`, [Polylux](https://polylux.dev/book/) `#pdfpc.speaker-note(...)` and [Mosaic](https://vincentarelbundock.github.io/mosaic/presenting/notes.html) `#m.note[...]`, or `#metadata((t: "Note", v: [...])) <pdfpc>` without a package.

## Security

- Compiled pages, slides and speaker notes have scripts, event handlers, embedded HTML and unsafe links removed before they are shown.
- The app runs under a content security policy that only allows its own scripts, the Typst compiler's WebAssembly, Google Fonts and the Iconify icon servers.
- Tectonic is downloaded only when you ask for it, and is checked against a fixed checksum. It runs in untrusted mode with limits on time and file size, and on memory on Linux. On Linux with kernel 5.13 or newer it can only read its own folder, system fonts and certificates. On Windows and macOS a LaTeX file can read other files on your computer.
- Files converted into Typst with Pandoc cannot read other files on your computer. A LaTeX file that uses `\input` is converted without the files it points to.
- Sign-in keys and tokens are kept in the system [keychain](#storage).
- The quick note, preview and audience windows can only use the few app commands they need.
- The presentation window gets only the permissions it needs to go full screen and close itself.

## Language Server

Typserif Desktop uses [`tinymist`](https://github.com/Myriad-Dreamin/tinymist) for hover documentation, go-to-definition, and richer diagnostics. It ships with the app, and its license is installed alongside it. If the bundled copy is missing, a `tinymist` on your `PATH` is used instead. The Arch package depends on the `tinymist` and `pandoc-cli` packages rather than bundling them.

The editor header shows the language server status. Without `tinymist` the editor still has syntax highlighting, autocompletion, and compiler diagnostics.

## Pandoc

Exporting to Word, LaTeX, Markdown and HTML, and converting those formats into Typst, uses [`pandoc`](https://pandoc.org), which ships with the app. Pandoc is licensed under the GPL, version 2 or later, and its license is installed alongside the app.

When building from source, `bun run tauri dev` and `bun run tauri build` download the pinned pandoc and tinymist releases for your platform into `src-tauri/binaries/` first. To fetch them on their own, for example before running `cargo` directly:

```bash
bun run fetch:sidecars
```

The pandoc and tinymist versions are set in the `sidecars` list in `scripts/fetch-sidecars.mjs`.

## Development

The app compiles Typst from source, so fetch the compiler into this repo's `typst/` folder first:

```bash
bun run fetch:typst
```

Run it again to move an existing `typst/` folder to the pinned commit. The commit is set in `scripts/fetch-typst.mjs`.

Then:

```bash
bun install
bun run tauri dev
```

Shared front-end code is imported with `#lib/...`, mapped in `package.json` under `imports`. `#lib/ts/name` points to `src/lib/ts/name.ts`, so leave off the `.ts`. `#lib/components/Name.svelte` keeps its `.svelte`. A new folder under `src/lib` needs its own entry there, because TypeScript does not add extensions to `imports` targets.

Larger parts are split into folders: calls to the Rust side are in `src/lib/ts/api/`, the app state in `src/lib/ts/state/`, the settings sections in `src/lib/components/settings/`, and the database in `src-tauri/src/db/`. Import from `#lib/ts/api` and `#lib/ts/state.svelte`, which export everything in their folders. A command used by a window other than the main one has to be listed in `src-tauri/src/system/window_access.rs`.

Pull requests target `main` and need one approval and passing `frontend`, `backend` and `code-rules` checks. The `code-rules` check fails when a change adds code comments or emojis. Run it locally with `python3 .github/scripts/check_code_rules.py main`.

To build a release bundle for your own platform:

```bash
bun run tauri build
```

On Linux, use `bun run build:linux` instead. It is the same command with `NO_STRIP=1` set, which the AppImage bundler needs on a rolling-release distribution. See [Platform notes](#platform-notes).

### Platform notes

`.msi` packages can only be built on Windows, because the WiX Toolset is Windows-only. Building on the target platform is the supported path for both Windows and macOS.

The Windows installers embed the WebView2 bootstrapper and run it when the runtime is missing. Windows 10 (April 2018 or later) and Windows 11 already ship it, so this only affects older systems. The NSIS installer asks whether to install for the current user or the whole machine.

macOS builds are unsigned. Gatekeeper blocks unsigned apps on first launch, so run `xattr -dr com.apple.quarantine "/Applications/Typserif Desktop.app"` after installing, or choose **Open Anyway** in System Settings, Privacy & Security.

On Linux with the NVIDIA driver, the app sets `WEBKIT_DISABLE_DMABUF_RENDERER=1` and `__NV_DISABLE_EXPLICIT_SYNC=1` at startup unless they are already set. This avoids blank windows and `Error 71` crashes. If you see either with another GPU, start the app with `WEBKIT_DISABLE_DMABUF_RENDERER=1`. If rendering still fails on an AMD GPU with a newer WebKitGTK, try starting the app with `WEBKIT_SKIA_ENABLE_CPU_RENDERING=1`. Prefer the `.deb`, `.rpm` or Arch package over the AppImage, because those use your system's WebKitGTK, which matches your graphics drivers.

### Release builds

`.github/workflows/build.yml` builds every package on GitHub Actions, each on its own platform:

| Runner | Packages |
|---|---|
| `blacksmith-4vcpu-ubuntu-2204` | `.deb`, `.rpm` and AppImage |
| `blacksmith-4vcpu-windows-2025` | `.msi` and NSIS `.exe` |
| `blacksmith-6vcpu-macos-26` | `.dmg` and `.app` for Apple Silicon and for Intel |
| `archlinux` container on `blacksmith-4vcpu-ubuntu-2604` | `.pkg.tar.zst` |

It runs on every `v*` tag and can also be started by hand. A tag push also creates a draft GitHub release with every package attached, ready to review and publish. The setup shared with `ci.yml` is in `.github/actions/setup`, and the Bun version is in `.bun-version`. The Arch package is built from `packaging/arch/PKGBUILD`, which also lists its dependencies. `.github/workflows/ci.yml` type-checks the front end and checks and tests the Rust code on every push to `main` and every pull request. `.github/workflows/code-rules.yml` runs the code rules check on every pull request.

### Updates inside the app

The app looks for `latest.json` in the latest published release and offers **Restart and update**. Each package updates with its own kind. The Arch package and builds made without a package only link to the download page.

- `src-tauri/src/system/updates.rs` checks, downloads and installs. `src/lib/ts/updates.svelte.ts` saves open work first.
- Every package is signed. The workflow needs the repository secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. The matching public key is in `src-tauri/tauri.conf.json`. Keep a backup of the private key, because installed apps only accept updates signed with it.
- `scripts/update-manifest.mjs` writes `latest.json` for the release. People get the update when the draft is published, not before.
- The tag has to match the version in `src-tauri/tauri.conf.json`, otherwise the build stops.

### Building locally for another platform

Building on the target platform is the supported path. The Typst compiler is a path dependency, so any machine or runner needs it checked out inside this repository:

```bash
bun run fetch:typst
```

Linux builds also need the WebKit and GTK development packages:

```bash
sudo apt-get install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libssl-dev patchelf
```

```bash
bun run build:linux
```

Build on Ubuntu 22.04 (the CI baseline) rather than a rolling-release distro. glibc compatibility only works forward, so a binary is only guaranteed to run on distros with a glibc version equal to or newer than the one it was built against. This won't cover musl-based distros like Alpine, or glibc-based distros older than the build machine.

On Arch, `packaging/arch/PKGBUILD` builds and installs a native package via `makepkg -si` from within `packaging/arch/`, instead of `bun run build:linux`.

## Contributors

Thanks to everyone who has contributed to Typserif Desktop:

- [nikhilweee](https://github.com/nikhilweee)

## Acknowledgements

Typserif Desktop is built on the work of many open-source projects and services:

- [Typst](https://typst.app/) and its open-source [compiler](https://github.com/typst/typst), which turns documents into PDF, PNG, SVG and HTML (Apache License 2.0). Thanks to the Typst team and contributors for making it possible to build tools like this.
- The authors of the packages and templates on [Typst Universe](https://typst.app/universe), which Typserif Desktop downloads and offers as templates.
- [tinymist](https://github.com/Myriad-Dreamin/tinymist) for language server features such as completions and hover help.
- [MiTeX](https://github.com/mitex-rs/mitex) for rendering LaTeX documents with Typst.
- [Tectonic](https://tectonic-typesetting.github.io) for full LaTeX documents.
- [Hayagriva](https://github.com/typst/hayagriva), Typst's bibliography format, used for `.yml` reference files.
- [Pandoc](https://pandoc.org/) for converting to and from Word, Markdown, LaTeX and HTML.
- [Tauri](https://tauri.app/) for the desktop shell, with [SvelteKit](https://svelte.dev/docs/kit), [Svelte](https://svelte.dev/), [Vite](https://vite.dev/) and [Tailwind CSS](https://tailwindcss.com/) for the interface.
- [CodeMirror](https://codemirror.net/) for the editor, with [codemirror-lang-typst](https://www.npmjs.com/package/codemirror-lang-typst) and [codemirror-lang-latex](https://www.npmjs.com/package/codemirror-lang-latex) for highlighting.
- [Marked](https://marked.js.org/) and [DOMPurify](https://github.com/cure53/DOMPurify) for Markdown previews.
- [PDF.js](https://mozilla.github.io/pdf.js/) for PDF previews and [Iconify](https://iconify.design/) for icons.
- [rusqlite](https://github.com/rusqlite/rusqlite) for local storage and [diffy](https://github.com/bmwill/diffy) for comparing versions.
- The services behind the citation tools: [doi.org](https://www.doi.org/), [Crossref](https://www.crossref.org/), [DataCite](https://datacite.org/), [arXiv](https://arxiv.org/), the [National Library of Medicine](https://www.ncbi.nlm.nih.gov/) for PubMed and PMC, [Semantic Scholar](https://www.semanticscholar.org/) and [Zotero](https://www.zotero.org/).
- The [GitHub REST API](https://docs.github.com/en/rest) for linking projects to repositories.

Each project keeps its own license. Typserif Desktop is not affiliated with any of them.

## License

Typserif Desktop is released under the [Apache License 2.0](LICENSE).

Typserif Desktop uses the [Typst](https://github.com/typst/typst) compiler, which is also released under the Apache License 2.0.

## Disclaimer

Typserif Desktop is a community application and is not affiliated with, endorsed by, or supported by the official Typst project. "Typst" is used only to describe the document language Typserif Desktop works with. Links to Typst documentation and Typst Universe open the official Typst website in your browser.

## Previews

<table>
  <tr>
    <td width="50%"><img src="images/workspace.png" alt="Workspace" width="100%"></td>
    <td width="50%"><img src="images/editor.png" alt="Typst editor with live preview" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="images/latex.png" alt="LaTeX editor" width="100%"></td>
    <td width="50%"><img src="images/drawing.png" alt="Drawing with Excalidraw" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="images/templates.png" alt="New from a template" width="100%"></td>
    <td width="50%"><img src="images/references.png" alt="Reference library" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="images/fonts.png" alt="Fonts and Google Fonts" width="100%"></td>
    <td width="50%"><img src="images/packages.png" alt="Packages" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><img src="images/settings.png" alt="Settings" width="100%"></td>
  </tr>
</table>

## Donate

If you like this project, consider donating to me. It will help me to maintain this project and make more projects like this.

As a broke college student, every donation goes straight to the important things: textbooks, energy drinks, and upgrading my diet from instant ramen to slightly more expensive instant ramen.

<div align="center">

<a href="https://ko-fi.com/sirblob"><img src="https://img.shields.io/badge/Donate_on_Ko--fi-FF5E5B?style=for-the-badge&logo=kofi&logoColor=white" height="40" alt="Donate on Ko-fi" /></a>

</div>
