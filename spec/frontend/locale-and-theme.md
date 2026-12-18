# Locale and theme

`createLocale` and `createTheme` are the helpers for the locale and the theme.

- `setLocale` and the theme `set` flush the store before they return, so the caller reads the new value. Solid 2 shows a store write after the batch flushes.
- The theme `set` with the current theme does nothing and does not call `onChange`.
- The theme helper does not store the theme and does not change the page. The app stores it in `onChange` and applies it in an effect.
