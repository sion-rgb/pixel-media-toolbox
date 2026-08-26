# Localization

Pixel Media Toolbox v1.3 supports:

- `zh-TW` — Traditional Chinese (default)
- `en` — English
- `ja` — Japanese

The selected language is stored locally and applied immediately without restarting. User-facing navigation, home, creator flows, tool names, settings, history, queue messages and PIXIE copy are resolved through `src/i18n.ts`.

Stable tool and action IDs remain language-neutral so saved Recipes, Watch Folder rules, job history and backend commands continue working when the language changes. Codec names, formats, technical diagnostics and third-party engine messages may remain in English to preserve accurate support information.

When adding a feature:

1. Add a stable English dictionary key.
2. Add `zh-TW` and `ja` translations.
3. Use `t(language, key)` for reusable copy or `localized(...)` for isolated three-language copy.
4. Keep stored option values and backend action IDs language-neutral.
