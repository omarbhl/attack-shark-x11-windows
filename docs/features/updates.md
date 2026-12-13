# Software updates

In **Settings → Software updates**, use **Check for updates** to review the latest stable GitHub release, including a version you skipped. The automatic check runs at startup and every 24 hours while the app runs. Turn it off to use manual checks only. Requests go to GitHub over HTTPS through Windows curl. Only a version check runs automatically. Users of v1.0.1 or earlier need to install an updater-enabled build manually once.

**Update now** downloads the Windows EXE and its detached signature. You can cancel before installation. The app waits for two seconds without desktop input, valid settings and idle configuration, recording and playback. Keep the EXE in a writable folder. If the app cannot back up existing settings or validate a download, installation stops.

The app backs up the original settings bytes in `%LOCALAPPDATA%\attackshark-x11-windows\backups`. Profiles, button mappings, macros, tray preferences and colors remain in `settings.json`. The updater replaces only the installed EXE. It does not program the mouse. A temporary helper waits for shutdown, verifies the package again, backs up the old executable and replaces it. If the replacement fails to start or does not signal readiness within 30 seconds, the helper attempts to restore and restart the previous EXE. A failed rollback leaves `previous.exe` in the adjacent hidden update folder for manual recovery.

## Publishing a compatible release

1. Bump Cargo’s package version and lockfile, run the release suite, and build the Windows EXE.
2. From the Windows user account holding the non-exportable CNG key `AttackShark-X11-Windows-Release-v1`, run `./scripts/sign-update.ps1 -Executable ./target/release/attackshark-x11-windows.exe`. Sign only the final reviewed binary. Changing it invalidates the signature.
3. Publish a stable GitHub release tagged `vMAJOR.MINOR.PATCH` with both `attackshark-x11-windows.exe` and `attackshark-x11-windows.exe.sig`. Keep the first non-heading line short for the app. Check the GitHub asset SHA-256 digest against the local EXE before publishing.
4. The pinned public key verifies a 64-byte P-256 signature over the ASCII string `attackshark-x11-windows.exe vMAJOR.MINOR.PATCH LOWERCASE_SHA256` using SHA-256. This detached signature is separate from Windows Authenticode. Protect the signing account. Losing access requires a manual upgrade to a build with a new trusted key.

Tests use private temporary directories and disposable keys. They do not replace the user's installation or require a physical mouse.
