<#
==============================================================================
Wex Neovim Auto-Installer (Windows PowerShell)
Configures and injects Wex syntax support into Neovim (lazy.nvim & packpath)
==============================================================================
#>

[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"

# 1. Resolve repository root and plugin absolute path
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$RepoRoot = (Get-Item (Join-Path $ScriptDir "..")).FullName
$VimPluginDir = Join-Path $RepoRoot "editors\vim"

if (-not (Test-Path $VimPluginDir)) {
    Write-Error "Error: Plugin directory not found at $VimPluginDir"
    exit 1
}

Write-Host "==> Detecting Neovim configuration paths on Windows..." -ForegroundColor Cyan

# 2. Determine Neovim config and data paths on Windows
$LocalAppData = [Environment]::GetFolderPath([Environment+SpecialFolder]::LocalApplicationData)
$NvimConfigDir = Join-Path $LocalAppData "nvim"
$NvimDataDir = Join-Path $LocalAppData "nvim-data"

# Format plugin path with forward slashes for Lua compatibility
$LuaVimPluginDir = $VimPluginDir.Replace("\", "/")

Write-Host "  • Repo Root       : $RepoRoot" -ForegroundColor Gray
Write-Host "  • Plugin Path     : $VimPluginDir" -ForegroundColor Gray
Write-Host "  • Neovim Config   : $NvimConfigDir" -ForegroundColor Gray
Write-Host "  • Neovim Data Dir : $NvimDataDir" -ForegroundColor Gray

# 3. Method A: Inject into Lazy.nvim (lua/plugins/wex.lua)
$LazyPluginsDir = Join-Path $NvimConfigDir "lua\plugins"
if (-not (Test-Path $LazyPluginsDir)) {
    New-Item -ItemType Directory -Path $LazyPluginsDir -Force | Out-Null
}

$LazyWexFile = Join-Path $LazyPluginsDir "wex.lua"
$LazyContent = @"
-- Wex Language Support for Neovim (Windows)
-- Generated automatically by Wex installer
return {
  {
    dir = "$LuaVimPluginDir",
    name = "wex.vim",
    ft = { "wex" },
    config = function()
      -- Optional extra setup if needed
    end,
  },
}
"@

Set-Content -Path $LazyWexFile -Value $LazyContent -Encoding UTF8
Write-Host "✓ Injected Lazy.nvim spec at: $LazyWexFile" -ForegroundColor Green

# 4. Method B: Native Packpath directory copy / link
$PackpathDir = Join-Path $NvimDataDir "site\pack\plugins\start"
if (-not (Test-Path $PackpathDir)) {
    New-Item -ItemType Directory -Path $PackpathDir -Force | Out-Null
}

$PackpathDest = Join-Path $PackpathDir "wex.vim"
if (Test-Path $PackpathDest) {
    Remove-Item -Path $PackpathDest -Recurse -Force
}

# Copy plugin files to packpath for instant native support
Copy-Item -Path $VimPluginDir -Destination $PackpathDest -Recurse -Force
Write-Host "✓ Installed to Neovim packpath at: $PackpathDest" -ForegroundColor Green

# 5. Method C: Tree-sitter queries
$QueriesDir = Join-Path $NvimConfigDir "queries\wex"
if (-not (Test-Path $QueriesDir)) {
    New-Item -ItemType Directory -Path $QueriesDir -Force | Out-Null
}

$SrcQueries = Join-Path $RepoRoot "editors\tree-sitter-wex\queries"
if (Test-Path $SrcQueries) {
    Copy-Item -Path "$SrcQueries\*.scm" -Destination $QueriesDir -Force
    Write-Host "✓ Installed Tree-sitter queries to: $QueriesDir" -ForegroundColor Green
}

Write-Host "`n🎉 Wex syntax highlighting successfully configured for Neovim on Windows!" -ForegroundColor Green
Write-Host "You can now open any .wex file (e.g. nvim fixtures\ProductCard.wex) to see it in action.`n"
