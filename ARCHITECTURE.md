# Antigravity Client Architecture

This document provides a high-level overview of the **Antigravity Client** desktop application structure.

---

## 1. Overview

Antigravity Client is a cross-platform desktop application built with **Tauri v2** (Rust) and **React** (TypeScript, Tailwind CSS). It provides a unified desktop launcher and local HTTP gateway interface for **Antigravity IDE**, **Antigravity 2.0**, and **Antigravity CLI**.

```
+-------------------------------------------------------------------+
|                        Antigravity Client                         |
|                                                                   |
|  +-----------------------+       +------------------------------+ |
|  |    React Frontend     | <---> |     Tauri IPC Command Layer  | |
|  |  (Dashboard & Status) |       |  (Launcher & Local Gateway)  | |
|  +-----------------------+       +--------------+---------------+ |
|                                                 |                 |
|  +----------------------------------------------+---------------+ |
|  |                     Core Modules (Rust)                      | |
|  |   local_proxy.rs  |  tunnel.rs  |  db.rs  |  dns.rs          | |
|  +----------------------------------------------+---------------+ |
+-------------------------------------------------|-----------------+
                                                  |
                                                  v
                                    Local Gateway (127.0.0.1:8047)
```

---

## 2. Module Layout

- **`src/App.tsx`** — Desktop user interface (authentication form, connection status, language switcher, quick actions).
- **`src-tauri/src/lib.rs`** — Tauri v2 application setup, tray menu, and IPC command handlers.
- **`src-tauri/src/local_proxy.rs`** — Minimal loopback HTTP proxy listener (`127.0.0.1:8047`) forwarding requests to the configured API endpoint.
- **`src-tauri/src/tunnel.rs`** — Connection lifecycle placeholder module.
- **`src-tauri/src/db.rs`** — Lightweight local JSON preferences storage (`~/.antigravity-client/config.json`).
- **`src-tauri/src/dns.rs`** — Standard OS hostname resolution helper.

---

## 3. Build & Distribution

- **Frontend**: `npm run build` (Vite + React + Tailwind CSS)
- **Desktop Bundle**: `cargo tauri build` (Windows `.exe`/`.msi`, macOS `.dmg`, Linux `.deb`/`.rpm`/`.AppImage`)
- **Prebuilt Releases**: Published on [GitHub Releases](https://github.com/loysger/Antigravity/releases).
