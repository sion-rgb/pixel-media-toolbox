# Platform Support - v1.1.0

| Platform | Release status | Evidence |
| --- | --- | --- |
| Windows 11 x64 | Tested and supported | Native Tauri build, Rust/React tests, real media suite, YouTube + Internet Archive download smoke test, full PDF acceptance suite, NSIS/MSI installation and native UI pass. |
| Windows 10 x64 | Untested | The stack may run with a current WebView2 Runtime, but no v1.1.0 test was performed. No support claim is made. |
| Windows ARM64 | Unsupported | No ARM64 tool bundle or installer is produced. |
| macOS | Unsupported for v1.1.0 | No macOS yt-dlp/Deno/qpdf/PDFium resources, build, signing, package or test. |
| Linux | Unsupported for v1.1.0 | No Linux runtime bundle, package or test. |

“Supported” here means the release was actually built and exercised, not merely that Tauri or an upstream library could theoretically target the platform.
