# Alogian Code releases

GitHub Actions checks the Rust project and builds Windows x64, macOS Apple Silicon, and macOS Intel binaries. Successful builds on `main` publish four release assets per platform: the `alogian` CLI and the ASTRA `ast-grep` helper. The release assets are named to match `install.ps1` and `install.sh`.

## Release a version

Update the version in the root `Cargo.toml`, commit the change to `main`, and push. The workflow reads that version and creates or updates the matching `v<version>` GitHub release after every platform build succeeds. Keep the installer asset names stable:

- `alogian-win32-x64.exe` and `ast-grep-win32-x64.exe`
- `alogian-darwin-arm64` and `ast-grep-darwin-arm64`
- `alogian-darwin-x64` and `ast-grep-darwin-x64`

The public installers download these assets directly from the latest GitHub release. No JavaScript package registry or Node.js publishing step is part of the release.
