<div align="center">

# ⚡ Wex

**The Wasm-First Frontend Language & Optimizing Compiler**

*Blazing fast static HTML, zero-runtime CSS, and WebAssembly-powered reactivity.*

[![Rust Edition](https://img.shields.io/badge/Rust-2021-orange.svg?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Safety](https://img.shields.io/badge/unsafe-forbidden-success.svg?style=flat-square)](Cargo.toml)
[![Wasm](https://img.shields.io/badge/target-WebAssembly-654FF0.svg?style=flat-square&logo=webassembly)](https://webassembly.org/)
[![Quality Gate](https://img.shields.io/badge/quality--gate-strict-blue.svg?style=flat-square)](docs/quality-gates.md)
[![Editor Support](https://img.shields.io/badge/editors-Neovim%20%7C%20Vim%20%7C%20VS%20Code%20%7C%20JetBrains%20%7C%20Helix%20%7C%20Zed%20%7C%20Emacs-brightgreen.svg?style=flat-square)](editors/)

---

[Key Features](#-key-features) • [Architecture](#-architecture) • [Quick Start](#-quick-start) • [Language Tour](#-language-tour) • [CLI Commands](#-cli-command-reference) • [Editor Setup](#-editor-ecosystem) • [Documentation](#-documentation)

---

</div>

## 💡 What is Wex?

**Wex** is a compiled frontend programming language and toolchain engineered to deliver web applications that are lighter, faster, and more robust than heavy JavaScript framework application shells.

Instead of shipping megabytes of JavaScript runtime code to the browser:
- 📄 **Static Content & SEO**: Pages compile to pure, pre-rendered static HTML with deterministic SEO metadata.
- 🎨 **Native Scoped CSS & Design Tokens**: Styles compile directly to optimized standard CSS and CSS custom properties without runtime styling libraries.
- 🚀 **Wasm-Backed Interactivity**: Dynamic state and event handlers compile to compact, lightweight WebAssembly modules and DOM patch plans.
- 🔒 **Full Memory Safety & Strict Quality**: The compiler codebase enforces `#![forbid(unsafe_code)]` across all crates with zero warnings tolerated.

---

## 🌟 Key Features

| Feature | Description |
| :--- | :--- |
| **Wasm-First Reactivity** | State mutations and event handlers execute in WebAssembly, generating surgical DOM patches without full page reloads. |
| **Compiler-Visible DOM** | The compiler inspects and validates the entire view tree, checking accessibility (ARIA, alt texts), security (URLs), and performance budgets. |
| **Integrated Design Tokens** | First-class `tokens` declarations validate spacing, colors, and typography at compile time. |
| **Scoped Styles & Media Queries** | Native `style scoped` declarations ensure style isolation with zero runtime CSS-in-JS overhead. |
| **Tailwind Compatibility** | Built-in `tw(...)` helper with static validation and conditional classes (`"opacity-50" when condition`). |
| **Pattern Matching & Control Flow** | First-class `if / else`, `match Some / None`, and keyed loops (`for item in list key item.id`). |
| **Zero-Config Developer Server** | Built-in HTTP server with MIME type handling (`application/wasm`) and hot reload support. |
| **Universal Editor Ecosystem** | Native syntax highlighting for Vim, Neovim (Tree-sitter), VS Code, JetBrains, Helix, Zed, and Emacs. |

---

## 🏗️ Architecture

Wex compiles `.wex` source files through a modern, multi-stage optimizing compiler pipeline:

```text
 ┌─────────────────┐
 │   Source .wex   │  Page / Component / Tokens / SEO declarations
 └────────┬────────┘
          ▼
 ┌─────────────────┐
 │   Lexer & AST   │  Lossless tokenization and concrete syntax tree
 └────────┬────────┘
          ▼
 ┌─────────────────┐
 │       HIR       │  High-Level Intermediate Representation & Scope resolution
 └────────┬────────┘
          ▼
 ┌─────────────────┐
 │    Typed IR     │  Type checking, Option safety, design token verification
 └────────┬────────┘
          ▼
 ┌─────────────────┐
 │    Render IR    │  DOM tree planning, accessibility linting, SEO verification
 └────────┬────────┘
          ▼
 ┌─────────────────┐
 │     Wex MIR     │  Mid-level IR for state mutations & DOM patch schedules
 └────────┬────────┘
          ▼
 ┌─────────────────────────────────────────────────────────────┐
 │                      Compiler Outputs                       │
 ├──────────────┬──────────────┬───────────────┬───────────────┤
 │  .html File  │  .css File   │  .wasm Module │ wex.host.js   │
 │ (Static DOM) │(Scoped Styles│ (Interactive  │ (Minimal glue │
 │  & Head SEO  │ & Variables) │    Patches)   │  & manifest)  │
 └──────────────┴──────────────┴───────────────┴───────────────┘
```

---

## 🚀 Quick Start

### 1. Prerequisites
- **Rust Toolchain**: 1.80+ (2021 edition)
- **Node.js**: 20+ (optional, for browser test runner)

### 2. Build the Compiler
Clone the repository and build the `wexc` CLI binary in release mode:

```bash
git clone https://github.com/jojo8356/Wex.git
cd Wex

# Build wexc CLI
cargo build -p wexc --release
```

The compiled binary will be available at `target/release/wexc`.

### 3. Compile a Wex Page
Compile an example component to static web artifacts:

```bash
# Development build with audit manifests
cargo run -p wexc -- build fixtures/ProductCard.wex --out dist --profile dev

# Production build with minification and pre-compressed sidecars (.br / .gz)
cargo run -p wexc -- build fixtures/ProductCard.wex --out dist --profile production --site https://example.com
```

### 4. Run the Local Development Server
Launch the built-in static development server with live preview:

```bash
cargo run-dev
# Or directly via wexc:
target/release/wexc serve --dir dist --host 127.0.0.1 --port 4173
```

---

## 📖 Language Tour

### 1. Interactive Counter (`examples/ClickCounter.wex`)
```wex
page ClickCounter {
  state count: Int = 0

  view {
    section(class: "counter") {
      h1 -> text("Click counter")

      p(aria-label: "Current count") {
        text(count)
      }

      button(onClick: event => count += 1, aria-label: "Increment count") {
        text("Increment")
      }
    }
  }

  style scoped {
    counter {
      display: grid;
      gap: token(space.2);
    }
  }
}
```

### 2. E-Commerce Product Card (`fixtures/ProductCard.wex`)
```wex
type Product = {
  id: ProductId
  name: String
  imageUrl: Url
  description: Option<String>
  stock: Int
}

seo ProductCard {
  title: "ProductCard - Wex"
  description: "Pre-rendered product page with static SEO."
  canonical: "https://wex.dev/products/product-card"
  lang: "fr"
  image: "https://wex.dev/og/product-card.png"
}

tokens ProductCard {
  space.2: 8px;
}

client component ProductCard(product: Product, cart: CartActions) {
  view {
    article(
      class: tw([ "product-card grid gap-3" "opacity-50" when product.stock == 0 ]),
      data-product-id: product.id,
      style: { display: grid; gap: token(space.2); }
    ) {
      img(src: product.imageUrl, alt: "Product Photo")
      div(aria-label: "Product Info") {
        text(product.name)
      }
      if product.stock == 0 {
        button(disabled: true) {
          text("Out of stock")
        }
      } else {
        button(onClick: event => cart.add(product.id)) {
          text("Add to cart")
        }
      }
      match product.description {
        Some(desc) {
          text(desc)
        }
        None {
          fragment {}
        }
      }
    }
  }

  style scoped {
    productCard {
      display: grid;
      gap: token(space.2);
    }

    buyButton:disabled {
      opacity: .5;
    }
  }
}
```

---

## 🛠️ CLI Command Reference

The `wexc` CLI provides high-level development, building, verification, and inspection commands:

```bash
# Build a single component or page
wexc build <file.wex> --out <dir> [--profile <dev|production>] [--site <url>]

# Build a multi-page project from config
wexc build-project --config wex-project.json --out dist

# Strict verification of build outputs against compiler reports
wexc verify --strict dist

# Serve the static build with correct Wasm MIME types
wexc serve --dir dist --host 127.0.0.1 --port 4173

# Inspect intermediate compiler representations
wexc inspect --emit <tokens|ast|hir|typed-ir|render-ir|wex-mir|report> <file.wex>

# Print human-readable component hierarchy
wexc tree fixtures/WexBoard.wex

# Package management
wexc init --name my-app
wexc add design-system@1.2.0
wexc install
wexc run build
```

---

## 🎨 Editor Ecosystem & Syntax Highlighting

Wex includes official syntax highlighters and integrations for all major text editors and IDEs in [`editors/`](editors/):

| Editor | Technology | Quick Setup |
| :--- | :--- | :--- |
| **Neovim** | Tree-sitter + Vimscript | `./scripts/install-nvim.sh` or `npm run install:nvim` |
| **Vim (8/9)** | Vimscript Regex | Copy `editors/vim` to `~/.vim/pack/plugins/start/wex.vim` |
| **VS Code / Cursor** | TextMate Grammar | Copy `editors/vscode` to `~/.vscode/extensions/` |
| **JetBrains** | TextMate Bundle | Import `editors/vscode` via **Settings → TextMate Bundles** |
| **Helix** | Tree-sitter Queries | See [`editors/helix/`](editors/helix/) |
| **Zed** | Tree-sitter Extension | See [`editors/zed/`](editors/zed/) |
| **Emacs** | `wex-mode` & `wex-ts-mode` | See [`editors/emacs/`](editors/emacs/) |

### ⚡ 1-Click Neovim Installer
Inject Wex syntax support and Tree-sitter queries into your local Neovim config:

```bash
# Linux / macOS
./scripts/install-nvim.sh

# Windows (PowerShell)
powershell -ExecutionPolicy Bypass -File scripts\install-nvim.ps1

# Universal npm command
npm run install:nvim
```

---

## 🧪 Testing & Quality Assurance

All crates strictly adhere to automated quality gates and memory-safety guarantees:

```bash
# Run syntax highlighter verification suite (31 fixtures, 8,200+ tokens)
npm run test:editors

# Run official performance benchmarks
npm run benchmark:official

# Run Playwright browser acceptance tests
npm run test:playwright:wexboard:acceptance
```

---

## 📂 Repository Structure

```text
Wex/
├── crates/
│   ├── wexc/                  # CLI binary entry point and commands
│   ├── wex_compiler/          # Lexer, parser, type checker, MIR, code generators
│   ├── wex_runtime_wasm/      # Lightweight Wasm runtime and DOM patch engine
│   ├── wex_test_support/      # Fixtures, test harnesses, snapshot helpers
│   └── xtask/                 # Cargo development task runners
├── editors/                   # Official IDE integrations (Neovim, VS Code, JetBrains...)
├── docs/                      # Specification, WEX_MANUAL.md, quality gates
├── fixtures/                  # Real-world test suites and sample components
├── examples/                  # Standalone example applications
├── scripts/                   # Installer scripts, search indexes, test utilities
└── tests/                     # Playwright acceptance tests & syntax verifiers
```

---

## 📄 License & Safety

This project is licensed under the repository terms.
All compiler code is written in pure safe Rust:

```rust
#![forbid(unsafe_code)]
```
