# Platform Support - v1.4.1

| Platform | Release status | Evidence |
| --- | --- | --- |
| Windows 11 x64 | Tested and supported | Native Tauri build, Rust/React tests, real media compatibility suite, media/PDF/OCR smoke tests, portable packaging and native UI pass. |
| Windows 10 x64 | Untested | The stack may run with a current WebView2 Runtime, but no v1.4.1 test was performed. No support claim is made. |
| Windows ARM64 | Unsupported | No ARM64 tool bundle or installer is produced. |
| macOS | Unsupported for v1.4.1 | No macOS runtime resources, OCR bundle, build, signing, package or test. |
| Linux | Unsupported for v1.4.1 | No Linux runtime bundle, package or test. |

“Supported” here means the release was actually built and exercised, not merely that Tauri or an upstream library could theoretically target the platform.
