#!/usr/bin/env bash
set -e

# ==============================================================================
# Wex Neovim Auto-Installer (Linux / macOS)
# Configures and injects Wex syntax support into Neovim (lazy.nvim & packpath)
# ==============================================================================

# Colors
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
BOLD='\033[1m'
NC='\033[0m'

# 1. Resolve repository root and editors/vim absolute path
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
VIM_PLUGIN_DIR="$REPO_ROOT/editors/vim"

if [ ! -d "$VIM_PLUGIN_DIR" ]; then
  echo -e "${YELLOW}Error: Plugin directory not found at $VIM_PLUGIN_DIR${NC}"
  exit 1
fi

echo -e "${BLUE}${BOLD}==> Detecting Neovim configuration paths...${NC}"

# 2. Determine Neovim config directory (XDG_CONFIG_HOME or ~/.config/nvim)
NVIM_CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/nvim"
NVIM_DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/nvim"

echo -e "  • Repo Root       : ${BOLD}$REPO_ROOT${NC}"
echo -e "  • Plugin Path     : ${BOLD}$VIM_PLUGIN_DIR${NC}"
echo -e "  • Neovim Config   : ${BOLD}$NVIM_CONFIG_DIR${NC}"
echo -e "  • Neovim Data Dir : ${BOLD}$NVIM_DATA_DIR${NC}"

# 3. Method A: Inject into Lazy.nvim (lua/plugins/wex.lua)
LAZY_PLUGINS_DIR="$NVIM_CONFIG_DIR/lua/plugins"
mkdir -p "$LAZY_PLUGINS_DIR"
LAZY_WEX_FILE="$LAZY_PLUGINS_DIR/wex.lua"

cat <<EOF > "$LAZY_WEX_FILE"
-- Wex Language Support for Neovim
-- Generated automatically by Wex installer
return {
  {
    dir = "$VIM_PLUGIN_DIR",
    name = "wex.vim",
    ft = { "wex" },
    config = function()
      -- Optional extra setup if needed
    end,
  },
}
EOF

echo -e "${GREEN}✓ Injected Lazy.nvim spec at:${NC} $LAZY_WEX_FILE"

# 4. Method B: Native Packpath symlink (works out of the box without lazy.nvim)
PACKPATH_DIR="$NVIM_DATA_DIR/site/pack/plugins/start"
mkdir -p "$PACKPATH_DIR"
PACKPATH_LINK="$PACKPATH_DIR/wex.vim"

if [ -L "$PACKPATH_LINK" ] || [ -d "$PACKPATH_LINK" ]; then
  rm -rf "$PACKPATH_LINK"
fi

ln -s "$VIM_PLUGIN_DIR" "$PACKPATH_LINK"
echo -e "${GREEN}✓ Linked to Neovim packpath at:${NC} $PACKPATH_LINK"

# 5. Method C: Copy tree-sitter queries if user has custom queries directory
QUERIES_DIR="$NVIM_CONFIG_DIR/queries/wex"
mkdir -p "$QUERIES_DIR"
if [ -d "$REPO_ROOT/editors/tree-sitter-wex/queries" ]; then
  cp "$REPO_ROOT/editors/tree-sitter-wex/queries/"*.scm "$QUERIES_DIR/"
  echo -e "${GREEN}✓ Installed Tree-sitter queries to:${NC} $QUERIES_DIR"
fi

echo -e "\n${GREEN}${BOLD}🎉 Wex syntax highlighting successfully configured for Neovim!${NC}"
echo -e "You can now open any ${BOLD}.wex${NC} file (e.g. ${BLUE}nvim fixtures/ProductCard.wex${NC}) to see it in action."
