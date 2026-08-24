#!/usr/bin/env python3
"""
Cross-platform Neovim auto-configuration installer for Wex.
Works identically on Linux, macOS, and Windows.
"""

import os
import sys
import shutil
import platform

def get_paths():
    repo_root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    vim_plugin_dir = os.path.join(repo_root, "editors", "vim")

    system = platform.system()
    if system == "Windows":
        local_app_data = os.environ.get("LOCALAPPDATA", os.path.expanduser("~/AppData/Local"))
        nvim_config_dir = os.path.join(local_app_data, "nvim")
        nvim_data_dir = os.path.join(local_app_data, "nvim-data")
    else:
        xdg_config = os.environ.get("XDG_CONFIG_HOME", os.path.expanduser("~/.config"))
        xdg_data = os.environ.get("XDG_DATA_HOME", os.path.expanduser("~/.local/share"))
        nvim_config_dir = os.path.join(xdg_config, "nvim")
        nvim_data_dir = os.path.join(xdg_data, "nvim")

    return {
        "repo_root": repo_root,
        "vim_plugin_dir": vim_plugin_dir,
        "nvim_config_dir": nvim_config_dir,
        "nvim_data_dir": nvim_data_dir,
        "system": system
    }

def main():
    paths = get_paths()
    vim_plugin_dir = paths["vim_plugin_dir"]
    nvim_config_dir = paths["nvim_config_dir"]
    nvim_data_dir = paths["nvim_data_dir"]

    print("=" * 70)
    print("🚀 WEX NEOVIM AUTO-CONFIG INJECTOR")
    print("=" * 70)
    print(f"  • OS              : {paths['system']}")
    print(f"  • Repo Root       : {paths['repo_root']}")
    print(f"  • Plugin Directory: {vim_plugin_dir}")
    print(f"  • Neovim Config   : {nvim_config_dir}")
    print(f"  • Neovim Data Dir : {nvim_data_dir}")

    # Format path for Lua (forward slashes)
    lua_plugin_path = vim_plugin_dir.replace("\\", "/")

    # 1. Inject Lazy.nvim drop-in file (lua/plugins/wex.lua)
    lazy_plugins_dir = os.path.join(nvim_config_dir, "lua", "plugins")
    os.makedirs(lazy_plugins_dir, exist_ok=True)
    lazy_wex_file = os.path.join(lazy_plugins_dir, "wex.lua")

    lazy_content = f"""-- Wex Language Support for Neovim
-- Generated automatically by Wex installer
return {{
  {{
    dir = "{lua_plugin_path}",
    name = "wex.vim",
    ft = {{ "wex" }},
    config = function()
      -- Optional custom setup
    end,
  }},
}}
"""
    with open(lazy_wex_file, "w", encoding="utf-8") as f:
        f.write(lazy_content)
    print(f"\n  ✓ [Lazy.nvim] Injected plugin spec -> {lazy_wex_file}")

    # 2. Setup native packpath for zero-config fallback
    packpath_dir = os.path.join(nvim_data_dir, "site", "pack", "plugins", "start")
    os.makedirs(packpath_dir, exist_ok=True)
    packpath_dest = os.path.join(packpath_dir, "wex.vim")

    if os.path.exists(packpath_dest) or os.path.islink(packpath_dest):
        if os.path.islink(packpath_dest) or os.path.isfile(packpath_dest):
            os.remove(packpath_dest)
        else:
            shutil.rmtree(packpath_dest)

    try:
        os.symlink(vim_plugin_dir, packpath_dest, target_is_directory=True)
        print(f"  ✓ [Packpath] Created symlink -> {packpath_dest}")
    except (OSError, NotImplementedError):
        shutil.copytree(vim_plugin_dir, packpath_dest)
        print(f"  ✓ [Packpath] Copied plugin files -> {packpath_dest}")

    # 3. Copy Tree-sitter queries
    queries_dest = os.path.join(nvim_config_dir, "queries", "wex")
    os.makedirs(queries_dest, exist_ok=True)
    queries_src = os.path.join(paths["repo_root"], "editors", "tree-sitter-wex", "queries")
    if os.path.exists(queries_src):
        for fname in os.listdir(queries_src):
            if fname.endswith(".scm"):
                shutil.copy2(os.path.join(queries_src, fname), os.path.join(queries_dest, fname))
        print(f"  ✓ [Tree-sitter] Installed query files -> {queries_dest}")

    print("\n" + "=" * 70)
    print("🎉 SETUP COMPLETE: Neovim is now fully configured for .wex files!")
    print("=" * 70)
    print("Try opening a Wex file:\n  nvim fixtures/ProductCard.wex\n")

if __name__ == "__main__":
    main()
