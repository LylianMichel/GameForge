# Outillage Windows pour GameForge Ultimate

## Relevé du 26 décembre 2026

Vérifications en lecture seule sur le poste de développement ARM64. Les versions ci-dessous décrivent ce poste et servent à reproduire le relevé.

| Élément | Valeur observée |
|---|---|
| Windows | 26H2, build 26300.10251, architecture ARM64 |
| Terminal | PowerShell 7.7.0, processus ARM64 |
| Git | 2.54.0.windows.1 |
| Rust et Cargo | 1.100.1, chaîne stable native `aarch64-pc-windows-msvc` |
| Cible Rust installée | `aarch64-pc-windows-msvc` |
| rustup | 1.29.4 |
| Node.js et npm | 22.18.0 et 10.9.3 |
| Installation Visual Studio détectée par vswhere | 18.13.12514.329, avec composants VC Tools ARM64 et x86/x64 |
| SDK Windows | Répertoire d’en-têtes 10.0.26100.0 |
| Microsoft Edge WebView2 Runtime | 159.0.4402.78 |

## Cibles et recette

| Cible | Prérequis constatés | Recette |
|---|---|---|
| Windows ARM64 | Poste natif disponible, chaîne Rust et cible ARM64 installées, composant MSVC ARM64, SDK et WebView2 détectés. | Relevé d’outillage terminé. Compilation, installation et exécution de l’application à vérifier lorsque le squelette sera disponible. |
| Windows x64 | Le composant MSVC x86/x64 est détecté sur le poste ARM64. La cible Rust `x86_64-pc-windows-msvc` n’y est pas installée. | Recette reportée. Poste ou environnement x64 de recette à identifier. Vérifier la chaîne native, WebView2, la compilation et l’exécution sur la cible au jalon prévu. |

## Reproduire le relevé

Depuis PowerShell, exécuter les commandes suivantes. Elles affichent les versions, les architectures et les composants détectés.

```powershell
[Runtime.InteropServices.RuntimeInformation]::OSArchitecture
[Runtime.InteropServices.RuntimeInformation]::ProcessArchitecture
$PSVersionTable.PSVersion
Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion' |
    Select-Object DisplayVersion, CurrentBuild, UBR

git --version
rustc -vV
cargo --version
rustup --version
rustup toolchain list
rustup target list --installed
node --version
npm.cmd --version

$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
if (Test-Path -LiteralPath $vswhere) {
    & $vswhere -all -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.ARM64 -property installationVersion
    & $vswhere -all -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationVersion
}

$kits = Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows Kits\Installed Roots' -ErrorAction SilentlyContinue
if ($kits.KitsRoot10) {
    Get-ChildItem (Join-Path $kits.KitsRoot10 'Include') -Directory | Select-Object -ExpandProperty Name
}

$edgeUpdatePaths = @(
    'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients'
    'HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients'
    'HKCU:\SOFTWARE\Microsoft\EdgeUpdate\Clients'
)
foreach ($path in $edgeUpdatePaths) {
    Get-ChildItem $path -ErrorAction SilentlyContinue |
        Get-ItemProperty |
        Where-Object { $_.name -match 'WebView2' } |
        Select-Object name, pv
}
```
