# Wex Extension for Visual Studio Code & JetBrains

Official language support for **Wex** (`.wex` files) in VS Code, Cursor, Windsurf, VSCodium, and JetBrains IDEs.

---

## 📦 Utilisation dans VS Code / Cursor / Windsurf

### Installation locale pour le développement
1. Copiez ce dossier dans votre dossier d'extensions VS Code :
   ```bash
   # Linux / macOS
   cp -r editors/vscode ~/.vscode/extensions/wex-language-support
   # Windows (PowerShell)
   Copy-Item -Recurse editors/vscode ~/.vscode/extensions/wex-language-support
   ```
2. Redémarrez VS Code ou rechargez la fenêtre (`Ctrl+Shift+P` / `Cmd+Shift+P` → `Developer: Reload Window`).
3. Tous les fichiers `.wex` sont maintenant colorés automatiquement !

---

## 💎 Utilisation dans JetBrains (IntelliJ, WebStorm, CLion, RustRover)

JetBrains supporte directement les grammaires TextMate :

1. Ouvrez votre IDE JetBrains (ex. IntelliJ IDEA, WebStorm).
2. Allez dans **Settings/Preferences** (`Ctrl+Alt+S` ou `Cmd+,`).
3. Naviguez vers **Editor** → **TextMate Bundles**.
4. Cliquez sur le bouton **`+`** (Add).
5. Sélectionnez le dossier `editors/vscode` de ce dépôt.
6. Cliquez sur **Apply** puis **OK**.
7. Ouvrez un fichier `.wex` : il sera automatiquement coloré avec les couleurs de votre thème JetBrains !
