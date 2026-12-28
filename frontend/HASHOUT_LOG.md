# HASHOUT_LOG · frontend · formMCP

Living log for formMCP's window. Source files stay comment-free; what they would have said lives here.

Current build version: v0.18.2
Last updated: 2026-12-25 · v0.18.2 one permission question at a time and 25 seconds for an agent, Could not be read, cancelled in Activity (#v0-18-2)
Last updated: 2026-12-23 · v0.18.1 the browser's right-click menu only in text fields (#v0-18-1)
Last updated: 2026-12-21 · v0.18.0 a side panel, a Start page and a page for each section, Settings as two joined panels, the menus from the keyboard (#v0-18-0)
Last updated: 2026-12-16 · v0.17.1 Vite 8.3.8 (#vite-838)
Last updated: 2026-12-14 · v0.17.0 one command list, the own titlebar and menu bar, the agent dock, providers and the assistant, the Android layouts; 2026-12-11 · v0.16.1 the Connecting agents line names the five agents; v0.16.0 a fifth client card, Grok, and cards that keep their names whole; 26 themes, FORM-DARK and FormMCP's accent in a Settings panel; the interface size engine, its Settings row and the zoom keys; the applications menu notice and switch; About shows the version; 2026-11-30 · v0.15.1 no window changes; v0.15.0 the Extensions menu takes the cap and the more-below hint, Licences in the footer, Not found with the path; 2026-11-20 · v0.14.1 no window changes; v0.14.0 no window changes; v0.13.0 FormVis's surfaces, text, borders, radii and shadows, Antigravity in the agent picker; 2026-11-19 · v0.12.0 a fourth client card, Antigravity, and four names under the title; 2026-11-19 · v0.11.0 the footer names the list's repository only; 2026-11-11 · v0.10.4 no window changes; 2026-11-10 · v0.10.3 no window changes; 2026-11-10 · v0.10.2 no window changes; 2026-11-09 · v0.10.1 app card overflow; v0.10.0 the demos inside the app; 2026-11-07 · v0.9.1 no window changes (Greg's README note on FormPortal updates); v0.9.0 the extension host; v0.8.4 no window changes (demos 2 and 3 in demos/); the splash page and the ready call; 2026-10-25 · the log names FormPortal's file check; the Safety panel; profiles and start selects; the HTTP bar, apps per agent and the Tools panel; no Skills filter or badge; clients, local state, switches and activity; the family list window

## v0.18.2 · an unanswered permission question, and states the engine now has {#v0-18-2}

### ext/extensions.ts · an agent does not wait for a person who is away
- refers-to: frontend/src/ext/extensions.ts :: serveAgents, consent handler, consentOpen · ../core/src/extensions.rs :: WAIT
- kind: fix
- logged: v0.18.2 · 2026-12-25

An agent's command for an extension that has not been allowed yet waits 25 seconds for the answer, less than most agents' own limit, and then fails with the words that the window is asking. The dialog stays open: the person's answer counts for the next call. Only this wait is short; a command that was allowed and is slow keeps the engine's five minutes. Agents call again while the dialog is open, so one question is shared by all who wait for it (`consentOpen`, by extension, version and permissions); without that each call would put one more dialog behind it, and Not Now would have to be pressed as many times.

### main.ts, home.ts · could not be read, cancelled, and a refused hook
- refers-to: frontend/src/main.ts :: ClientState, LINK, showClients, describe, pollLog, hookForm · frontend/src/home.ts :: wanted
- kind: change
- logged: v0.18.2 · 2026-12-25

`unknown` is the engine's word for an answer from Claude Code that it cannot read (../core/HASHOUT_LOG.md#v0-18-2). Connect is off in that state, as it is for `taken`, because the entry may be a good one. A call the agent stopped reads cancelled in Activity and is not in the colour of a failure. The engine refuses a hook whose program cannot be started; the line stays in the field so it can be corrected, while the saved hook is the old one.

## v0.18.1 · right-click never opens the browser's menu {#v0-18-1}

### browser-menu.ts, main.ts, public/splash.html · the browser's menu only where text is typed
- refers-to: frontend/src/browser-menu.ts (new) :: keepsBrowserMenu, hideBrowserMenu · frontend/src/main.ts :: the first call · frontend/public/splash.html :: script · ../src-tauri/HASHOUT_LOG.md#v0-18-1
- kind: fix
- logged: v0.18.1 · 2026-12-23

The window is a web page, so a right-click opened the web view's own menu: Back, Refresh, Save as, Print. The module is the same file in every Form app. It keeps that menu only where text is typed, for Cut, Copy and Paste; `closest("input")` alone would also keep it on sliders, checkboxes and colour swatches, such as the accent in Preferences. `.xterm` is for the apps with a terminal: xterm moves its text box under the pointer, so the menu there is Cut, Copy, Paste; this window has none. Android is skipped, because there a long press selects text and no browser menu exists. The splash has one line in the script it already had. An extension's panel is a sandboxed page from another origin, so this module cannot reach into it; the shell puts the same rule there (../src-tauri/HASHOUT_LOG.md#v0-18-1), and the sandbox is not loosened for it.

## v0.18.0 · Settings as two joined panels, and the menus from the keyboard {#v0-18-0}

### home.ts, home.css, index.html · a side panel, a Start page, and a page for each section
- refers-to: frontend/src/home.ts (new) :: mountHome, showPage, setCount, checkApps, canCheckApps, toggleSidePanel, sidePanel, pages · frontend/src/styles/home.css (new) · frontend/index.html :: #home, [data-page], [data-sheet], [data-go], #ext-slot · frontend/src/menus.ts :: pageCommands, filter, view.panel, agents.check · frontend/src/main.ts :: home, openSetup · frontend/src/providers.ts :: togglePanel · frontend/src/dock.ts · frontend/src/ext/extensions.ts :: slot, page, showPanel, openPanel
- kind: feature
- logged: v0.18.0 · 2026-12-21

The owner's word: every app has FormDeck's home but formDAM, formAT, form.md and formledger. The window was one page of stacked sections. Each is now a page with its markup, ids and handlers as they were, so nothing had to be written again. The buttons that opened a section (`profiles-toggle`, `safety-toggle`, `dock-toggle`, `assistant-toggle`, `notices-toggle`, the demos' toggle) are the side panel's rows: their own click handler still runs first and loads what the section needs, then the click reaches `#home`, and `pages` shows that page and puts `hidden` right on every `[data-sheet]`. Both happen in one task, so nothing is painted between them. `showPage` is for code that needs a page and no loading. Without `#home`, as in the demos' own pages, `mountHome` and `showPage` do nothing and the old layout works as before; the demos' type checks pass.

The panel is the family's: 232 px, 180 to 420, hidden by dragging under 120, the arrow tab, keys and a double click on its edge. Width and hiding are `formmcp.homeNav` and `formmcp.homeNavHidden` in the window's storage, where the theme and the Preferences window's place are, and are read before the body is shown. The first page is always Start. Under 720 px the panel is a row of pages. The page itself adapts to its own width (a container query), since the panel can take 420 px of a small window.

Check the apps is the doctor from the window with no new engine command: `tool_load`, which the Tools panel already used, starts one app the way an agent's call does and gives its tools or FormPortal's reason. The apps are asked one after another, each with the doctor's 20 seconds, and only when the person asks. What needs attention without starting anything (a client whose program is gone, a name taken by another server, no FormPortal, an app that cannot be reached) comes from the snapshot. formMCP adds no servers of others, so the start card has no such button. On Android the check and Open FormPortal are left out, because neither works there, and the card tells about Termux.

The status line was between the cards and the list; it is now at the foot of the window on every page. Settings is called Preferences in the window, as in the rest of the family; ids and the engine's names stay.

### settings-window.ts, settings.ts · two panels and a wire
- refers-to: frontend/src/settings-window.ts :: SettingsWindow, SECTIONS, spot · frontend/src/styles/settings-window.css · frontend/src/settings.ts :: openSettings · frontend/index.html :: the gear button
- kind: change
- logged: v0.18.0 · 2026-12-21

Settings is the family's floating pair: the sections on the left, the section's controls on the right, and a wire from the chosen section to the panel. It moves by its head and remembers the place, the rail folds to icons and remembers that, the arrow keys walk the sections, and Escape closes it and gives the focus back to the gear. The existing controls were moved into it, not rewritten, so their ids and handlers are the same. The frame can take the focus itself, because after a drag the focus was on the page and Escape was not heard. The gear is FormDeck's.

### titlebar.ts, app.css · the menu rules of the family
- refers-to: frontend/src/titlebar.ts :: openMenu, closeMenu, more, keyClosed, keyOpen, mountMenuKeys, asking · frontend/src/styles/app.css :: .menu-drop
- kind: feature
- logged: v0.18.0 · 2026-12-21

Alt or F10 reaches the menu bar, Alt with a letter opens a menu, and the arrows, Home, End, Enter, Escape, Tab and typed letters work inside. A menu is at most 75% of the window's height, stays inside its edges, scrolls, and shows a pill when there is more below. The keys are quiet while a dialog is open; every dialog on the page is looked at, not only the first.

### main.ts, providers.ts · "kept" in place of "in the keychain"
- refers-to: frontend/src/main.ts · frontend/src/providers.ts · frontend/index.html :: the safety note · ../core/HASHOUT_LOG.md#v0-18-0
- kind: change
- logged: v0.18.0 · 2026-12-21

A value may be in the encrypted file, so the rows no longer claim the keychain.

## v0.17.1 · Vite 8.3.8 {#vite-838}

### package.json · vite 8.3.8 clears the network-exposed dev server advisory
- refers-to: frontend/package.json :: devDependencies.vite · frontend/package-lock.json (written by npm, not by hand) · ../THIRD-PARTY-NOTICES.txt (the Vite entry, as `setup/notices.py` writes it)
- kind: fix
- logged: v0.17.1 · 2026-12-16

GHSA-p4f5-76q4-ffq7 (critical): Vite 8.3.0 to 8.3.6 lets a dev server exposed to the network run code sent to it, and the pin was 8.3.5 (from the launch-editor entry under v0.1.0 below), so CI's `npm audit` failed. formMCP's dev server is never exposed (`server.host` is false) and only Vite's module preload helper is built into the window, so users were never at risk; the family rule is zero findings. `npm install --save-exact vite@8.3.8` moved the pin to 8.3.8, the newest 8.3 release, not to 8.4.x as `npm audit fix --force` offers, so the build tool stays on the minor the window was built and checked with. npm moved rolldown and its bindings with it. The notices name Vite 8.3.8, because `--check` refuses 8.3.5 once 8.3.8 ships. It rides in 0.17.1 with the Android fix, so one pull request passes its checks; the separate Vite pull request prepared for formMCP is not needed.

## v0.17.0 · the Android suite release {#v0-17-0}

### commands.ts, menus.ts, titlebar.ts, platform.ts · one command list, the own titlebar and the menu bar
- refers-to: frontend/src/commands.ts :: Command, MENUS, register, run, inMenu, mountShortcuts, toolName · frontend/src/menus.ts :: mountMenus, mountTitlebarSetting · frontend/src/titlebar.ts :: mountTitlebar, setOwnTitlebar, layout, menubar, controls, draggable, edges, overflow, sendNative · frontend/src/platform.ts :: OS, FORM, OWN_TITLEBAR, engineCall · frontend/index.html :: #titlebar
- kind: change
- logged: v0.17.0 · 2026-12-14

Contract C4. Every menu item is one entry in `commands` (id, label, menu, shortcut as `Mod+key`, enabled, run); the menu bar, the macOS global menu, the shortcuts, the assistant's tools and Android's overflow menu all read it. Most items press the window's existing buttons, so a command does exactly what the button does and nothing is written twice. On Linux and Windows the titlebar is one row: the icon, File, Edit, View, Agents, Window, Help, the title centred, then minimise, maximise or restore and close; the empty titlebar drags the window and a double click maximises or restores, both done here (`startDragging`, `toggleMaximize`) rather than with Tauri's drag attribute, whose own double-click handling would toggle twice. Eight edge strips call `startResizeDragging` and hide while maximised. With the desktop's titlebar (Linux setting) or in a browser, the same menu bar is a row of its own. On macOS nothing is drawn: the groups go to `menu_set`, again 50 ms after any change of the list. On Android the bar is an app bar with the title and an overflow menu that lists every command under its menu's name; with a desktop-sized window and a pointer it is the menu bar row. The bar's nodes are built once before `booting` is removed; opening a menu adds one dropdown node and closing removes it. Shortcuts the browser and the zoom keys already handle are not caught again, and on macOS the native menu owns them all.

### providers.ts · the provider setting and the assistant panel (C2)
- refers-to: frontend/src/providers.ts :: mountProviders, converse, tools · frontend/index.html :: #provider-form, #provider-key-form, #custom-form, #assistant-switch, #assistant
- kind: change
- logged: v0.17.0 · 2026-12-14

formMCP has no language model feature of its own, so C2 gives it the setting and a small assistant panel, off until Settings turns it on. Settings gains Provider (the nine presets and every custom entry, the address, editable only for Ollama and custom ones, the model typed or picked from `GET /models` through Models), Key (kept in the keychain; the field is cleared as soon as it is sent and the window only learns whether one is kept) and Custom (name, address, model, key). The assistant sends the conversation and the enabled commands as tools with no arguments; each tool call runs that command through `run`, the result goes back as "done" or "not available now", and it stops after six rounds. Window, Edit, Quit and the dock's start items are not offered to the model.

### dock.ts · the agent dock (C3)
- refers-to: frontend/src/dock.ts :: mountDock, show, start, terminal · frontend/index.html :: #dock-toggle, #dock
- kind: change
- logged: v0.17.0 · 2026-12-14

Agents opens the dock: the entries found on this computer with Start (or Choose for Ollama and the providers), then a Not found group with each install line, then Open Terminal and Agent Activity and Setup, which scrolls to the agent cards and the activity log. The same entries are the Agents menu, enabled only when found. On Android the rows come from the app: the four Termux agents, Ollama by address and the providers.

### titlebar.ts, dock.ts, providers.ts, index.html, main.ts · round 2 review
- refers-to: frontend/src/titlebar.ts :: sendNative · frontend/src/dock.ts :: show, nodes · frontend/src/providers.ts :: show · frontend/index.html :: .client[data-client="grok"], #agent · frontend/src/main.ts :: AGENTS, whereText, showSnapshot
- kind: change
- logged: v0.17.0 · 2026-12-15

The macOS menu was sent only when the list changed, so items whose enabled state follows a button (Profiles, Safety, Start or Stop HTTP) stayed grey after the first snapshot. `sendNative` now also runs 50 ms after any `disabled`, `hidden` or `aria-checked` change in the page and on focus, and sends only when the menu differs from the last one sent. The dock keeps one row node per entry and moves it between Found and Not found, changing only the text that changed; the provider select adds, renames and removes single options. Grok reads Grok Build in the card, Apps for and the status lines. On Android a row shows its engine address when that app's engine answers (C9), and the status line says how many answered.

### app.css, tokens.css · the bars, the dock and the assistant in the window's own look
- refers-to: frontend/src/styles/app.css :: .titlebar, .menubar, .menu-drop, .window-control, .resize-edge, .dock, .assistant, html[data-form] · frontend/src/styles/tokens.css :: --titlebar-h, --resize-edge
- kind: change
- logged: v0.17.0 · 2026-12-14

Menus reuse the Extensions menu's `.ext-menu` and `.ext-item`, the panels reuse `.safety` and `.profile-row`; colours, spaces and radii are the existing tokens, and the layers are `--z-raised`, `--z-overlay` and `--z-drag`. Phone layout is one column with wrapping tools; tablet keeps the desktop layout with 36 px touch targets.

## v0.16.1 · demos 2 and 3 show Grok {#v0-16-1}

### index.html · the Connecting agents line names the five agents
- refers-to: frontend/index.html :: .demo-card .demo-line (Connecting agents)
- kind: change
- logged: v0.16.1 · 2026-12-11

The Demos list's line for demo 2 said the config is written "for Claude Code, Codex and Cursor", from before Antigravity; demo 2 now shows all five agents' files, so the line names Claude Code, Codex, Cursor, Antigravity and Grok. The line wraps in its card, so the longer text moves nothing else.

## v0.16.0 · the FormAI suite release {#v0-16-0}

### index.html, main.ts, ext/extensions.ts, styles/app.css · a fifth client card, Grok
- refers-to: frontend/index.html :: .sub, .clients [data-client="grok"], #agent · frontend/src/main.ts :: AGENTS · frontend/src/ext/extensions.ts :: AGENT_LABELS, COMMANDS · frontend/src/styles/app.css :: .clients
- kind: change
- logged: v0.16.0 · 2026-12-11

Grok gets a card like the other four and a row in the Apps for picker; the extension commands that take an agent name it. Five cards in one row leave each about 100 px at the window's smallest width, so the row became a grid of columns at least 156 px wide: five side by side in the default 900 px window, three and two in a narrow one. The columns depend on the width only, so the cards never move while the window runs.

### styles/app.css · each client card keeps its name whole
- refers-to: frontend/src/styles/app.css :: .client, .client-name, .client .btn
- kind: fix
- logged: v0.16.0 · 2026-12-11

With five cards in the default window each is about 165 px wide, and the name beside the Connect button was cut ("Claude C..."). The name now has the card's first row to itself; the state and a smaller Connect button (24 px, small type) share the second. The card is 64 px tall, fixed, so a longer state or Disconnect never changes its size.

### family-themes.ts, settings.ts, main.ts, index.html, tokens.css, app.css · 26 themes, FORM-DARK and FormMCP's accent
- refers-to: frontend/src/family-themes.ts :: THEMES, DEFAULT_THEME, DEFAULT_ACCENT, accentInk, applyTheme, setTheme, setAccent · frontend/src/settings.ts :: mountSettings, OTHERS · frontend/src/main.ts :: applyTheme, mountSettings · frontend/index.html :: #settings-toggle, #settings, #theme-pick, #accent-pick, #accent-reset · frontend/src/styles/tokens.css :: --accent-color, --accent-ink, --accent-soft, :root[data-oled], body.theme-light · frontend/src/styles/app.css :: .switch-track::after, .safety-form input[type="color"], .settings
- kind: change
- logged: v0.16.0 · 2026-12-11

The window had one dark look and followed the system's light setting. It now offers the family's 26 themes (`family-themes.ts`, the family file with two app lines changed: `DEFAULT_ACCENT` is FormMCP's hue `#9fe7ff` from the family's app-hues list, and the theme kept under the id `github-dark` is labelled Harbor Dark, because CONTRIBUTING.md keeps other products' names out of theme names). formMCP had no themes of its own, so all 26 come from the family set: six light, FORM-DARK and AMOLED Black among them. FORM-DARK is the default. The family variables are formMCP's own (`--bg-*`, `--border-*`, `--text-*`), so they apply as they are; the light-only control and sheen values moved from the `prefers-color-scheme` block to `body.theme-light`, which `applyTheme` sets. The AMOLED themes (`data-oled`) also make the floating surfaces (`--float`, `--glass-solid`) `#000000`, so menus and dialogs are true black too. `--accent-soft` is mixed from the chosen accent; `--accent-ink` (black or white by contrast, from `accentInk`) colours the knob of a switch that is on, the one mark drawn on the full accent. The choice is kept in localStorage under the family key with the family's appearance version; formMCP saved no look before, so nobody has a choice to keep, and everyone starts in FORM-DARK, including people whose system is set to light (they pick Light, Paper or another light theme once). `applyTheme` runs first in `main.ts` while the body is still hidden by `booting`, so the first frame is already themed. Settings is a new panel beside Profiles and Safety, built from the Safety panel's classes, that works in a browser preview too; opening it closes Profiles, Safety and Demos, and opening one of those closes it. The demos run this same `main.ts`, and their pages have no Settings panel, so `mountSettings` does nothing there; they take the theme.

### ui-scale.ts, main.ts · the interface size engine
- refers-to: frontend/src/ui-scale.ts :: UI_SCALE_PRESETS, clampScale, readScale, bootScale, setScale, syncScale, zoomIn, zoomOut, zoomReset, scaleChord · frontend/src/main.ts :: bootScale
- kind: change
- logged: v0.16.0 · 2026-12-11

The family's `ui-scale.ts`, copied as it is. In the app the shell applies the scale before the page paints, so `bootScale` does nothing there; in a browser preview it sets CSS zoom from localStorage. `bootScale` runs first in `main.ts`, before the theme and before any node is built. formMCP had no zoom or size setting of its own, so there is nothing to carry over.

### settings.ts, index.html, main.ts, app.css · Interface size in Settings, and the zoom keys
- refers-to: frontend/src/settings.ts :: mountScale, mountScaleKeys · frontend/index.html :: #scale-pick, #scale-custom, .settings-hint · frontend/src/main.ts :: mountScaleKeys · frontend/src/styles/app.css :: .settings .safety-body, .settings .safety-row, .settings .safety-form, .settings-hint
- kind: change
- logged: v0.16.0 · 2026-12-11

Settings has an Interface size row: the family presets (75, 90, 100, 110, 125, 150%) in a select, with Custom, and a number field for any size from 50 to 200% (a value out of range is pulled in and shown as applied). The field always shows the current size, so nothing appears or goes when Custom is picked. Ctrl or Cmd with `+`, `-` and `0` go through `scaleChord` everywhere in the window, the demos included; formMCP has no canvas or other use for those keys. The macOS menu's Zoom items send `formmcp:zoom` and the window runs the same `zoomIn`, `zoomOut` and `zoomReset`, so the keys and the menu share one path and the menu items carry no accelerators of their own (the key would otherwise zoom twice). Each change and the startup read (`syncScale`) update both controls in place. Checked in a browser at 75% and 150% (the 150% case as the minimum 560 by 560 window, which the page zoom makes a 373 px wide page): the two Settings rows wrap there, and the rows are a column of fixed-size boxes rather than grid rows, because grid rows took the height of the unwrapped line and the second line overlapped the next row.

### desktop-entry.ts, index.html, main.ts, app.css · the applications menu notice and switch
- refers-to: frontend/src/desktop-entry.ts :: mountDesktopEntry · frontend/index.html :: #menu-row, #menu-switch, #menu-notice, #menu-notice-remove, #menu-notice-close · frontend/src/main.ts :: mountDesktopEntry · frontend/src/styles/app.css :: .menu-notice, .menu-notice-text
- kind: change
- logged: v0.16.0 · 2026-12-11

At start the window asks `desktop_entry_status` once. When the shell has just added the entry (`added`), one notice says so, with Remove (turns it off through `desktop_entry_set(false)`, which also takes the entry and its icons out) and Close. formMCP had no toast or notice component, so the notice is one fixed card at the bottom of the window on the `--z-toast` layer: it covers nothing that moves and shifts no layout when it appears. Settings gets a Linux row with the switch "Add to the applications menu (AppImage)", shown only when the shell says the window runs from an AppImage; the row sits in the Settings panel, closed at start, so showing it moves nothing on screen. In a browser preview and in the demos (no Settings row there) nothing is asked.

### index.html, main.ts, app.css · About shows the version
- refers-to: frontend/index.html :: #notices, .notices-about, #about-version, #notices-toggle · frontend/src/main.ts :: __APP_VERSION__ · frontend/src/styles/app.css :: .notices, .notices-about
- kind: change
- logged: v0.16.0 · 2026-12-11

formMCP has one window and no home or start screen, so the family's home side panel header does not apply. Its footer's Licences panel becomes About and licences: a first line names FormMCP, its version (`__APP_VERSION__`, the version the header already shows, taken from package.json at build time) and nodemode.ai, above the licence note and the notices. The panel gained a grid row for that line; its height is unchanged.

## Unreleased · Licences in the footer {#notices}

### index.html, notices.ts, styles/app.css · the third-party notices in the window
- refers-to: frontend/index.html :: #notices, #notices-toggle · frontend/src/notices.ts :: mountNotices · frontend/src/main.ts · frontend/src/styles/app.css :: .notices, .notices-note, .notices-text, .notices-toggle
- kind: change
- logged: unreleased · 2026-11-29

The window has no settings pane, so the notices sit behind a Licences button in the footer: the panel is in the page from the first frame and only toggles `hidden`, and the text is read once, through the `notices` command, the first time it opens. In a browser preview there is no command, so the panel says where the file is instead. Colours, spaces and radii come from the tokens; the panel is a fixed 260 px with the text scrolling inside it.

## v0.15.0 · the Extensions menu keeps inside the window {#v0-15-0}

### ext/extensions.ts, app.css · the Extensions menu takes the cap and the more-below hint
- refers-to: frontend/src/ext/extensions.ts :: MENU_SHARE, MENU_PAD, menuCap, the menu's construction, showMore, fitMenu, openMenu, buildMenu, the toggle's click · frontend/src/styles/app.css :: .ext-menu, .ext-menu-list, .ext-menu-more
- kind: fix
- logged: v0.15.0 · 2026-11-30

FORM-MENU-OVERLAP-FIX 1.2.0, section 3b (group D: the window has no in-window menu bar). The Extensions menu hangs from its toolbar button (CSS `top: calc(100% + var(--sp-1))`, unchanged) and lists every ready extension's commands, so it can grow long. Its cap was `max-height: 60vh` from the stylesheet, which ignores where the button sits: in a 480 px window, with the button about 250 px down, a 288 px menu ran past the bottom edge. Its floor is the button's bottom edge plus the gap, where the stylesheet already puts it. On opening it is unhidden at `visibility: hidden`, given an inline `max-height` of `menuCap(top)` (three quarters of the window, never past the bottom less 4 px, from its own measured top), scrolled to its first row, given the hint state at once (`showMore(true)`), then shown. A window resize while it is open recomputes the cap. The rows now live in `.ext-menu-list`, the scroller, inside the card, which no longer scrolls; the card holds the pill `.ext-menu-more`. The mask fades the bottom rows into the card's own `--float` background while rows remain; the pill uses the card's `--float`, `--edge-strong`, `--ink-soft` and `--radius-pill`. `buildMenu` fills the list and refreshes the hint; the keyboard handler still finds the rows as the menu's buttons. Placement, colours, border and padding are unchanged.

Removed from app.css `.ext-menu`:

```css
  display: grid;
  max-height: 60vh;
  overflow-y: auto;
```

Removed from extensions.ts (the toggle's click and buildMenu):

```ts
  toggle.addEventListener("click", () => {
    const open = menu.hidden;
    menu.hidden = !open;
    toggle.setAttribute("aria-expanded", String(open));
    if (open) (menu.querySelector("button") as HTMLButtonElement | null)?.focus();
  });
    menu.replaceChildren(...items);
```

## Unreleased · a gone program {#unreleased}

### main.ts, app.css · Not found with the path
- refers-to: frontend/src/main.ts :: ClientState, LINK, showClients · frontend/src/styles/app.css :: .client[data-link="missing"] .client-state
- kind: change
- logged: unreleased · 2026-11-29

A card whose state is `missing` reads "Not found: <path>" in `--fault`, cut with an ellipsis in the same one-line state box (no layout shift), and the full path is the state's title. Its button says Connect, which writes this program in place of the gone one. `program` is optional in the type, so the demo shim, which sends none, still compiles.

## v0.13.0 · Antigravity is its own choice, FormVis's surfaces {#v0-13-0}

### styles/tokens.css · the window takes FormVis's surfaces, text, borders, radii and shadows
- refers-to: frontend/src/styles/tokens.css :: :root, @media (prefers-color-scheme: light)
- kind: change
- logged: v0.13.0 · 2026-11-20

The family's design decision of wave 7: FormVis's token names are the family's names, and surfaces, text, borders, radii and shadows take FormVis Studio Dark's values; the accent, the base font size, the spacing, the z-index scale (layers.css, unchanged: raised 10, overlay 30, toast 40, which FormVis gives other values) and the native window frame stay formMCP's. tokens.css now defines the FormVis names it uses (`--accent-color`, `--bg-primary`, `--bg-secondary`, `--bg-tertiary`, `--bg-node`, `--bg-hover`, `--bg-scrim`, `--border-color`, `--border-light`, `--border-soft`, `--text-primary`, `--text-secondary`, `--text-muted`, `--radius-xs` to `--radius-xl`, `--shadow-sm` to `--shadow-window`) with FormVis's values, and formMCP's own names stay, each defined once as an alias the way FormPortal's design/tokens.css does it: `--ground` is `--bg-primary`, `--pane` `--bg-secondary`, `--float` `--bg-tertiary`, `--edge` `--border-color`, `--edge-strong` `--border-light`, `--ink`, `--ink-soft`, `--ink-faint` and `--focus` the three text values, `--shadow` `--shadow-lg`, the glass fills mixed from `--bg-secondary`, `--accent` `--accent-color` (still #f97316). Radii: `--radius-s` 8 (`--radius-md`, unchanged), `--radius-m` 14 to 10 (`--radius-lg`), `--radius-l` 22 to 12 (`--radius-xl`); formMCP's own `--radius-xl` (28) was a FormVis name with another value and now has FormVis's 12. The control fills, sheen, selection, `--fault` and `--live` are neutral or status values, not the blue-grey palette, and stay. The light block (the system's light setting, still the only switch) takes FormVis's first light profile ("Light") for the same names. No stylesheet rule was rewritten; app.css reads the same names. Seen in the built demo at 900x780, dark and light, before and after: every surface changed, the positions and sizes of the bar, tools, client cards, app cards and footer are equal, the console holds no error; a cold load under 4x CPU throttle showed only #111111 in the corner in every frame (no white, no #14161b).

### app.css · four client cards fit the 900 px window
- refers-to: frontend/src/styles/app.css :: .client-name, .client .btn
- kind: fix
- logged: v0.13.0 · 2026-11-20

With four client cards at the window's configured 900 px, "Claude Code" wrapped onto two lines and pushed its state line out of the 56 px card (seen in the rebuilt demo 1, which uses this stylesheet). The Connect button in a client card no longer keeps the 96 px minimum width of other buttons (its text and padding set its width), and the name stays on one line, cut with an ellipsis only if a card is narrower still. Seen in demo 1 at 900x780: all four names and states on their own lines.

### index.html, main.ts, ext/extensions.ts · Antigravity in the agent picker
- refers-to: frontend/index.html :: #agent · frontend/src/main.ts :: AGENTS · frontend/src/ext/extensions.ts :: AGENT_LABELS, CATALOGUE, select
- kind: change
- logged: v0.13.0 · 2026-11-20

The Apps for picker has a fifth option, Antigravity, between Cursor and Other agents, in the order of the engine's `CLIENT_KEYS`; the save-profile label reads "Save Antigravity's settings" for it. The extension commands that take an agent (`set_for`, `profile_save`, `profile_use`, `select_agent`) name five values and accept `antigravity`. The engine counts a session as Antigravity when its name holds "antigravity"; that name has not been seen from the real program (see core/HASHOUT_LOG.md).

## v0.12.0 · four agent programs {#v0-12-0}

### index.html · the line under the title names four programs
- refers-to: frontend/index.html :: .sub
- kind: change
- logged: v0.12.0 · 2026-11-19

"One connection from Claude Code, Codex, Cursor and Antigravity to the Form family". Same node, a longer string in a slot that already takes the rest of the row. The demo pages keep their own copies of the header with three names: they are recorded states with three clients and were not rebuilt. The Demos panel's line about demo 2 still says three, which is what that demo shows. The agent picker and the extension commands that take an agent still say claude, codex, cursor or other, because those are the per-agent switches, which did not change.

### index.html, app.css · a fourth client card, Antigravity
- refers-to: frontend/index.html :: .client[data-client="antigravity"] · frontend/src/styles/app.css :: .clients
- kind: feature
- logged: v0.12.0 · 2026-11-19

The engine's snapshot now lists four clients (see core/HASHOUT_LOG.md, "Antigravity is the fourth client"). The card for the fourth is in index.html from the first frame, the same three nodes as the others; `showClients` and the Connect handler find cards by `data-client`, so main.ts is unchanged. `.clients` no longer names a column count: `grid-auto-flow: column` with `grid-auto-columns: minmax(0, 1fr)` gives one equal column per card, four here and still three in the demo pages, whose own copies of the header keep three cards. Not looked at in a browser or in the app's window, and the frontend's own checks were not run (its packages are not installed on the build machine; no TypeScript changed). At the default 1100 px each card is about 260 px wide; near the 560 px minimum four cards are tighter than three were. The per-agent switches (the agent picker, profiles) are unchanged: an Antigravity session counts as "other agents" there, because nobody has seen the name Antigravity gives when it connects.

## v0.11.0 · gateway wave 1 {#v0-11-0}

### main.ts · the footer names the registry version, not a commit
- refers-to: frontend/src/main.ts :: the source line under the list
- kind: change
- logged: v0.11.0 · 2026-11-19

`core/data/family.json` no longer records a commit (see core/HASHOUT_LOG.md, the family spec entry), so the footer reads "List from <repository> <version>" with no bracketed short hash. Same node, same text slot; only the string is shorter.

### main.ts · the footer names the repository only
- refers-to: frontend/src/main.ts :: the source line under the list
- kind: change
- logged: v0.11.0 · 2026-11-19

The list no longer carries the registry version (see core/HASHOUT_LOG.md, "the source line names the repository only"), so the first frame's footer reads "List from <repository>". The snapshot then writes the engine's own line into the same node, as before. Same node, same flexible text slot, a shorter string; nothing else in the page moves. Type-checked through the demo projects, which include this file (`tsc --noEmit -p demo`); the window itself was not opened here.

## v0.10.0 · the demos inside the app {#v0-10-0}

### demos-bundle.ts, vite.config.ts · the built demo pages ship in the window's bundle
- refers-to: frontend/demos-bundle.ts :: DEMO_FOLDERS, shipped, served, demosBundle · frontend/vite.config.ts :: plugins · frontend/tsconfig.json :: include
- kind: decision
- logged: v0.10.0 · 2026-11-09

The family rule is that every app opens all of its demos from inside the app. formMCP's three demos are not documents: each is the real window run on a shim for Tauri's `invoke`, in a prepared state (demo 1 on the family list with the Lab, demo 2 with a virtual home folder and two connected agents, demo 3 with a recorded session and nine simulated installs). The faithful and safe way to show that state in the app is to run the same pages, so the plugin copies each demo's committed build (`index.html` and `assets/`, never `src/`, README or CREDITS) into the bundle at the same relative places (`demo/`, `demos/connect/`, `demos/safety/`), which keeps the strip's links between the three working. In `vite` dev the same files are served by a middleware that answers only those paths. Nothing is duplicated in the tree, and the demos stay one build: the release commit rebuilds them as before, and the app ships what the browser demos show. The bundle grows by about 1.5 MB.

### index.html, demos.ts, main.ts, ext/extensions.ts, app.css · the Demos button and panel, and demo.open for agents
- refers-to: frontend/index.html :: #demos-toggle, #demos · frontend/src/demos.ts :: DEMOS, demoCommand, mountDemos · frontend/src/main.ts :: the mountDemos call · frontend/src/ext/extensions.ts :: Options.own, serveAgents · frontend/src/styles/app.css :: .bar:has(.demos-toggle), .demos-toggle, .demos, .demo-cards, .demo-card, .demo-shot
- kind: decision
- logged: v0.10.0 · 2026-11-09

formMCP has no Start page and no menu bar in the window, so the Demos section is a fixed panel like Profiles and Safety, opened by a Demos button at the right of the title bar (a fourth grid column only when the button is there, so the demo pages' copy of the header is unchanged). Both are in index.html from the first frame; opening toggles `hidden`, nothing is built later, and the previews have fixed sizes. Opening Demos closes Profiles, Safety and the Extensions panel; opening any of them closes Demos (the Extensions panel is watched for its `hidden` attribute, since extensions.ts opens it from its menu). Each card is the demo's own screenshot from demo 1's media (formMCP's own art, already credited), a title, one line and Open, found by `data-demo-open`; the panel says plainly that a demo is a sandboxed copy that never reaches the agents, settings, keys or apps. Open calls the shell's `open_demo`; in a browser preview it opens the page in a new tab. `mountDemos` returns at once where the panel is absent, so the demo pages, which import main.ts, are unaffected. Agents reach the same code: the engine's `demo_open` posts `demo.open` to the window's mailbox with the id `formmcp`, and `serveAgents` hands such requests to `own` (demos.ts's `demoCommand`) instead of looking for an extension.

## v0.9.0 · the extension host {#v0-9-0}

### src/ext/host-bridge.ts · the kit, unchanged
- refers-to: frontend/src/ext/host-bridge.ts · NOTICE.md
- kind: decision
- logged: v0.9.0 · 2026-11-07

The Form Extension Contract kit's `host/host-bridge.ts`, copied whole (`cp`) and never edited, copied again after the lead's 07:47 kit update (`open`, `MountOptions.onRequest`, the headless idle clock): the sandboxed frame, the origin check, permissions, timeouts, grants per id, version and permission set in local storage, and the 256 KB store. formMCP adapts it by passing handlers in `ext/extensions.ts`.

### src/ext/extensions.ts, main.ts · the host in the window
- refers-to: src/ext/extensions.ts :: watchInvoke, mountExtensions, CATALOGUE, MUTATING, snapshotDoc, applyDocument, runOne, select, openPanel, runCommand, buildMenu, fillRow, updateRows, reload, poll, serveAgents, consent, theme · src/main.ts :: invoke, the mountExtensions call before `booting` comes off
- kind: decision
- logged: v0.9.0 · 2026-11-07

`mountExtensions` builds every node (the Extensions button and its menu, the hidden Undo, the Extensions panel, the dock section, the dialog, the consent dialog, the hidden frame holder) in the same task as the rest of the window, before `booting` is removed, so the first frame is the final layout; it changes no markup in index.html, which keeps the demo's copy of the page working unedited. formMCP has no menu bar, so the menu is a popover under a button in the filter row, on the overlay layer; Undo keeps its place with `visibility`. The panel and the dock are fixed-height sections like Profiles and Safety (opening Profiles or Safety closes the panel, and the panel closes them). Rows are kept in a map by id and refilled only when their record or grant state changed; rows already shown keep their place and a new extension is appended after them (sorted again at the next start), so a reload moves nothing on screen; the list is never rebuilt. This follows formcut's note in the round's contract issues (section 8). The menu is rebuilt only when the ready commands change, and it is hidden then.

`watchInvoke` wraps the window's own invoke, so every command main.ts or an extension runs that changes settings sends `document.changed` (debounced 50 ms), and a `snapshot` that differs from the last one sends it with `refresh`; selection is the Apps for picker and the filter chips, `selection.changed` on either. The document is the snapshot joined with the bundled family list; the commands are the window's own minus the safety, secret, hook, tracing, token, HTTP, connect and export ones, plus `select_agent`, `select_filter` and `refresh`. `document.apply` marks the settings first (`settings_mark`), runs the ops through invoke, puts the mark back on a failure, and after a change shows Undo, which restores the mark; a change the person makes afterwards withdraws Undo, because restoring would also take that back. Consent is a native modal `<dialog>`, asked before any frame exists (the kit's `open` for panels, `runCommand` for headless commands), one at a time through a queue; Allow is stored by the kit, Not Now is not, so the next activation asks again, and a panel the person did not allow does not open. `notify` writes the status line, coloured by level for 6 s. In the app, frames load from `formext://` and lists come from window commands (real Tauri is told apart from the demo's shim by `__TAURI_INTERNALS__`); in a browser they come from `/api/extensions`, served by `extensions-dev.ts`. The window takes agent requests every second (which also tells the engine it is open) and polls the stamp every 2 s while focused.

### extensions-dev.ts, vite.config.ts, vite.demo.config.ts · the browser route
- refers-to: frontend/extensions-dev.ts :: extensionsDev, handle, run, cli · frontend/vite.config.ts :: plugins · frontend/vite.demo.config.ts :: plugins
- kind: decision
- logged: v0.9.0 · 2026-11-07

A Vite plugin for the dev and preview servers only: `GET /api/extensions`, `/api/extensions/stamp` and `/api/extensions/files/{id}/{version}/{path}`, plus the agent mailbox (`GET /api/extensions/requests`, `POST /api/extensions/requests/{rid}`), each by running `formmcp-cli extensions ...` (`FORMMCP_CLI`, else `target/release` or `target/debug`), so the Rust resolver and its file checks are the only ones. The file is streamed from the canonical path the CLI returns, with the CLI's headers. The mailbox routes need an `X-FormMCP: 1` header, which a page on another origin cannot send without a preflight the server never answers. Vite warns that the config imports `./extensions-dev` without an extension under its future native loader; adding `.ts` needs `allowImportingTsExtensions`, left for later. The demo's shim gained `settings_mark` and `settings_restore` (demo/src/shim.ts) so the browser fixture build can undo.

### styles/app.css · the extension surfaces
- refers-to: src/styles/app.css :: .status[data-level], .ext-wrap, .ext-undo, .ext-menu, .ext-item, .ext-sep, .ext-panel, .ext-head, .ext-row, .ext-chip, .ext-state, .ext-path, .ext-dock, .formext-frame, .ext-dialog, .ext-consent-*, .ext-headless
- kind: decision
- logged: v0.9.0 · 2026-11-07

Tokens only; the menu on `--z-overlay`; the dialogs in the top layer, so no z-index. The global `.btn` grid placement is reset inside the new rows, as the profile rows do.

### src/ext/extensions.ts · files.save confirms the name; tool_load is no undo step
- refers-to: src/ext/extensions.ts :: confirmName, saveFile, CATALOGUE.tool_load
- kind: fix
- logged: v0.9.0 · 2026-11-07

Section 6 says a host with no save dialog asks the person to confirm the name in its own dialog before saving into Downloads; the window saved at once. A second modal `<dialog>` (built with the others before `booting` comes off, so it adds nothing to the first layout) shows the name in a text field; Save or Enter keeps it (an emptied field falls back to the asked name), Cancel or Escape answers -32002. `tool_load` starts an app to list its tools and changes no setting, so it is marked as a read: before, an extension's Load from App lit Undo and said "Undo puts the settings back", which would have undone nothing it did.

### src/ext/extensions.ts · no fetch from a file:// page
- refers-to: src/ext/extensions.ts :: fetchJson
- kind: fix
- logged: v0.9.0 · 2026-11-07

The three offline demos open over file://, where `fetch("/api/extensions")` is a cross-origin request Chrome blocks and logs as a console error, every second for the agent mailbox. `fetchJson` now fails at once without a request on a `file:` page, so the panel shows its empty state with the reason and the console stays clean.

## v0.8.2 · the splash page and the ready call {#v0-8-2}

### public/splash.html, src/main.ts · the card and app_ready
- refers-to: frontend/public/splash.html; src/main.ts :: end of module (booting removal, app_ready)
- kind: decision
- logged: v0.8.2 · 2026-11-07

splash.html is formvis's card with FormMCP's name, icon (formmcp.png) and done hook (`formmcpSplashDone`): a transparent html and a body that is the card (16 px radius, 1 px edge, #0a0a0a), the 72 px icon, one line, and the 180 by 3 px family-gradient bar on the 2.6 s curve. main.ts invokes `app_ready` three animation frames after the `booting` class comes off, so the shell reveals the window once the first real layout is painted; in a browser there is no invoke and nothing happens.

## v0.7.1 · the log names FormPortal's file check {#v0-7-1}

### main.ts · describe
- refers-to: src/main.ts :: describe (app-start)
- kind: decision
- logged: v0.7.1 · 2026-10-25

An app start checked against FormPortal's record reads "files as FormPortal installed them". Text only, in a row that clips to one line, so nothing moves; typecheck and build passed, the window was not run again for it.

## v0.7.0 · the Safety panel {#v0-7-0}

### index.html, main.ts, app.css · Safety
- refers-to: index.html :: #safety-toggle, #safety, #safety-note, #secret-form, #secret-app, #secret-name, #secret-value, #secret-save, #redact-switch, #verify-switch, #hook-form, #hook-before, #hook-after, #hook-save, #trace-form, #trace-address, #trace-save, #safety-list · src/main.ts :: Safety, SecretRow, showSafety, safetyCall, loadSafety, closeSafety, twoClick, appName, describe · src/styles/app.css :: .safety, .safety-body, .safety-row, .safety-form, .safety-switches, .safety-list
- kind: fix
- logged: v0.7.0 · 2026-10-25

Safety sits beside Profiles and opens a panel of fixed height (212 px, 148 px in windows under 640 px tall) whose body scrolls; opening one closes the other. The secret value is a password field, cleared after Keep, and never read back: the panel shows names and whether each is in the keychain. The first throttled run measured CLS 0.0014: the kept secrets list sat under the Secrets row and its new row pushed the rows below about 2.5 s after the click. Then 0.0005 with the lists moved to the end, because the secrets list sat above the recorded installs. Now one list at the end of the panel, recorded installs first and secrets last, so a new secret only appends: CLS 0 at dark 1040 by 780 and light 640 by 520. Record again and Remove take a second click within four seconds. The log describes hook refusals, refused starts (stage verify) and how many secrets a call hid.

## v0.6.0 · profiles and start selects {#v0-6-0}

### index.html, main.ts · the Profile picker and panel
- refers-to: index.html :: #profile-pick, #profiles-toggle, #profiles, #profile-form, #profile-name, #profile-save, #profile-import, #profile-file, #profile-note, #profile-list · src/main.ts :: showProfiles, profileAction, profileNameOk, showAgent, START_LABELS, describe
- kind: decision
- logged: v0.6.0 · 2026-10-25

The Profile picker follows the Apps for picker: it shows and sets the chosen agent's profile. The panel is a fixed 168 px section between the filter row and the cards, opened only by its button, so nothing moves while its content changes. Import reads the chosen file in the page (no path is sent to the shell, so no file dialog plugin is needed) and sends its text. Delete wants a second click within 4 s. A switch an agent's profile turns off shows off, locked, with the profile named in its title. The start select sits with the card's switches.

### app.css · four layout fixes found by the checks
- refers-to: src/styles/app.css :: .profile-row .btn, #profile-save, .app-switches, .clients, .http, .status, .tools, .profiles, .log
- kind: fix
- logged: v0.6.0 · 2026-10-25

The global `.btn` places buttons in grid column 2 (for the agent cards), so the profile row's Export and Delete landed on each other; the row resets it. The Save button's label names the agent, and its width changing moved Import (CLS 0.0002); it has a fixed width. At 640 by 520 with the panel open the fixed rows shrank and the status line slid under the HTTP bar; they no longer shrink, and the activity panel gives way to 72 px. In the real window (WebKitGTK) a card's wrapped switch row was not counted in its height, so Always show tools hung over the card's edge (Chromium did count it); the switches now stack in a grid. The filter row wraps rather than scroll sideways.

## v0.5.0 · the HTTP bar, apps per agent and the Tools panel {#v0-5-0}

### index.html, main.ts · fixed places for new controls
- refers-to: index.html :: .http, #http-state, #http-copy, #http-rotate, #http-toggle, #agent · src/main.ts :: row, makeSwitch, showAgent, showHttp, showSnapshot, renderTools, describe, AGENTS
- kind: decision
- logged: v0.5.0 · 2026-10-25

The HTTP bar is a fixed 40 px row under the agent cards and the agent picker sits in the filter row, both in the first frame. Every card gets an On for switch (all apps, since an app without a server is still listed and suggested); its label has a minimum width so naming another agent does not move the switch beside it. Cards with an MCP server move Always show tools beside it and gain a Tools button. Copy setup puts the address, the header and a Claude Code command on the clipboard (a hidden textarea when the clipboard API is refused) and never shows the token on screen; New token wants a second click within 4 s, as Discard does in formskills. The activity log names the new events; before this they read as a failed call.

### app.css · the open Tools panel grows its own card
- refers-to: src/styles/app.css :: .apps, .app, .tool-panel
- kind: fix
- logged: v0.5.0 · 2026-10-25

The panel has a fixed height (168 px) and appears on the click, so its content arriving moves nothing. At 640 by 520 the first run found the open panel drawn over the next card: the list has a definite height (it scrolls), so CSS grid leaves no free space and keeps auto rows at their base size, which the card's `min-height` (196 px) sets, instead of growing them to the content. `grid-auto-rows: max-content` sizes each row to its card; `align-items: start` keeps the cards beside an open one at their own height. Checked at 640 by 520 and 1040 by 780, dark and light: CLS 0.

## v0.4.1 · no Skills filter or badge {#v0-4-1}

### index.html, main.ts, app.css · two chips, one badge
- refers-to: index.html :: .chips · src/main.ts :: Filter, row, apply · src/styles/app.css :: .badge-skills (removed)
- kind: decision
- logged: v0.4.1 · 2026-10-24

Skills belong to formskills (owner), so the window shows All and MCP server only, each card carries the MCP badge and its state, and the count line reads "N apps · M with an MCP server". The v0.1.0 entries below that mention the Skills chip and badge describe the earlier window. Measured again in Chromium at 4x CPU and a slow network, with the stubbed bridge and without it, dark and light: CLS 0, no page error.

## v0.4.0 · clients, local state, switches and activity {#v0-4-0}

### index.html and main.ts · every live value has its slot from the first frame
- refers-to: index.html :: .clients, #status, .log · src/main.ts :: row (app-local, switch), showSnapshot, showClients, setText · src/styles/app.css :: .client, .btn, .status, .app-local, .log, .source
- kind: decision
- logged: v0.4.0 · 2026-10-24

The first frame is still built synchronously from the bundled list, with the body hidden until it is complete. What arrives later (the snapshot, client states, activity) only fills slots that already have their size: each client card is 56 px with a one-line state and a button at least 96 px wide (so Connect and Disconnect take the same room); the status line is one line high; each app card has a local line of at least 24 px holding its install and reach text and, for apps with a server, the switch; the activity panel is 132 px with its own scroll; the footer's source text fills a flexible box aligned right. `setText` writes only when the text changes. A first measurement found one shift of 0.0007 when the source text changed length inside a right-aligned span; making the span fill the footer removed it. Measured in Chromium at 4x CPU and a slow network with a stubbed bridge (snapshot after 900 ms, log lines every 2 s), dark and light, with real clicks on Connect, a switch and the filters: CLS 0, no page error. In a browser with no bridge the status line says to open the app, the client states read "Not known here", and the switches stay off and disabled: CLS 0.

### main.ts · actions change only their own node
- refers-to: src/main.ts :: connect and switch handlers, refresh, pollLog
- kind: rationale
- logged: v0.4.0 · 2026-10-24

Connect and Disconnect disable their button while the change runs, then show the client's new state and a line in the status; a switch saves and shows what `settings.json` now holds, and the status says clients see it when they next start formMCP. The snapshot is read at start and again when the window regains focus, at most every 10 s. The activity log is polled every 2 s from the last offset; new rows are appended at the bottom, the panel follows them only when it was already at the bottom, failed calls are in the fault colour, and past 300 rows the oldest are dropped (inside the panel's own scroll).

## v0.1.0 · the family list window {#v0-1-0}

### index.html and main.ts · the first frame is the final layout
- refers-to: index.html :: html.booting · src/main.ts :: rows, apply · src/styles/app.css :: html.booting body
- kind: decision
- logged: v0.1.0 · 2026-10-24

The list is imported from `../../core/data/family.json` at build time (`fs.allow` names `../core/data`), the same bytes the engine compiles in, so there is nothing to fetch and nothing to wait for. `html` carries `booting` and the body is `visibility: hidden` until `main.ts` has created every row, written the version, the source line and the count, and only then removes the class; the page background is the theme's ground colour throughout, so there is no white or partial frame. Sampled every 150 ms in Chromium at 4x CPU and a slow network: hidden with 0 rows, then shown with all 21, never in between; CLS 0.

### main.ts · filters toggle, never rebuild
- refers-to: src/main.ts :: apply
- kind: decision
- logged: v0.1.0 · 2026-10-24

The three chips set `hidden` on the existing rows (only when it changes) and rewrite the one count line; `aria-pressed` marks the chosen chip. No row is created or removed after boot. Checked with real clicks under throttling: CLS 0 through All, MCP server, Skills and back.

### Rows and badges
- refers-to: src/main.ts :: row, badge · src/styles/app.css :: .app, .badge
- kind: rationale
- logged: v0.1.0 · 2026-10-24

A row is the name (not translated), the kind, the summary, and a badge line: MCP and Skills filled with the accent colours when the app has them, dashed and faint (with an `aria-label` saying "not yet") when it does not, and the state (Live in the success colour, Public, or Coming for prelaunch). Rows sit in an auto-fill grid with a 280 px minimum and a 132 px minimum height, so the badge line lines up across a row.

### styles · family tokens and layers
- refers-to: src/styles/tokens.css, src/styles/layers.css
- kind: rationale
- logged: v0.1.0 · 2026-10-24

Copied from FormTray (the family's newest shell, same owner and licence) so formMCP looks like the rest of the family, dark by default and light when the system is light. FormTray's per-app hue tokens are replaced by formMCP's accents, orange `--accent` and violet `--accent-2`, from the owner's icon. The layer scale is unchanged; v0.1.0 stacks nothing, so no `z-index` is used yet.

### package.json · vite 8.3.5 clears the dev server's launch-editor advisories
- refers-to: frontend/package.json :: devDependencies.vite · frontend/package-lock.json
- kind: fix
- logged: v0.7.2 · 2026-10-25

Family rule from `FAMILY_DEV_PLAN.md` v0.4.x Phase 2b (formai_dev sidecar): every frontend installs with zero `npm audit` findings. Vite 8.3.2 carries a `launch-editor` with two command-injection advisories in the dev server (ledger FB-004); 8.3.5 clears them. Dev dependency only, nothing in the shipped bundle changed. Verified after `npm install`: `npm audit` reports 0 vulnerabilities, `npm run typecheck` passes, `vite build` succeeds (outDir outside the repo), and the dev server answers 200 on `http://localhost:5620/` with no Network address printed.

### Rows keep their content inside the card
- refers-to: src/styles/app.css :: .app, .app-badges, .app-where
- kind: fix
- logged: v0.10.1 · 2026-11-09

Owner report: on the cards with "On for Claude Code" (FormCut, FormEncoder), the Tools button and the Live pill spilled past the card's edge. `.app` is a grid with no column template, so its one column grew to the longest line that cannot wrap, the installed line (`app-where`, nowrap) plus the Tools button, and every child overflowed the card by the same amount. Measured in Chromium with an installed, reachable line in every MCP row: 34 px at a 760 px window, 82 px at 1100 and 1440, on every MCP card in both themes. The column is now `minmax(0, 1fr)` with `min-width: 0` on the card, the installed line takes the free space and shrinks to its ellipsis, and the badge line wraps. Re-measured at 600, 760, 900, 1100, 1440 and 1920 px in dark and light: nothing outside any card, client card or header.
