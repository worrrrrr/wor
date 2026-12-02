# Releases

Every `v*` tag runs `.github/workflows/release.yml` on a Windows runner and
publishes these artifacts:

| Artifact | Contents |
| --- | --- |
| `WOR-Setup.exe` | Inno Setup installer for Windows x64; installs Desktop, TUI, server, and the built Web app |
| `wor-windows-x64.zip` | Portable bundle: `wor-desktop.exe`, `wor-server.exe`, `wor-cli.exe`, `web/`, `start-wor.ps1` |
| `SHA256SUMS.txt` | SHA-256 checksums for both artifacts |

The portable bundle's `start-wor.ps1` starts the server with the bundled Web app
and opens the Desktop app against `%APPDATA%\WOR\wor.sqlite3`.

## Creating a release

```sh
git tag v0.1.0
git push origin v0.1.0
```

The workflow can also be run manually (`workflow_dispatch`); manual runs upload
workflow artifacts without creating a GitHub Release.

## Verifying a download

```powershell
Get-FileHash .\WOR-Setup.exe -Algorithm SHA256
```

Compare the value with `SHA256SUMS.txt` from the same release.
