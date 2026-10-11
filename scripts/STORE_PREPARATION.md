# Store preparation — pixel-media-toolbox

The release-windows.ps1 entrypoint checks and builds the existing product without publishing, changing prices or enabling payments. Use a new absolute output directory. Runtime files are not committed; where runtime-lock.json exists, supply the approved matching runtime bundle before building. Missing files/hash mismatches fail closed.

Installer candidates are unsigned. The reserved Store Identity/Publisher, clean Windows 10/11 install/update/uninstall, data migration, third-party notices and model/GPL rights, ARM64 (if advertised), WACK and actual Store entitlement tests are separate gates. Do not relabel these builds Store-ready or reuse an immutable published installer URL for different bytes.

MSIX is preferred after app-specific dependency and writable-data checks. No final price, payout/tax information, credential or live commerce setup is stored here. Existing free features remain unchanged.
