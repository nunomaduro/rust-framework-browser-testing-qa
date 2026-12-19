# Localization

A concert hall's site in English, French, German, Polish, and Arabic, which runs right to left. The framework has no translations of its own, so the app carries them. It has strings with an English fallback, CLDR plural categories, and numbers, prices, and dates written in each locale's style. Its validation messages are built per locale with `Rules`, `Rule::message`, and `Rules::label`.

The language comes from the session, where the switcher or a `?lang=` link saves it. Without a choice, a `locale` cookie decides, then the browser's `Accept-Language`, then English. A `?lang=` link redirects to the same page without the parameter, so a later switch isn't undone by the address.

## What it stresses

- plural forms at every boundary of each language's categories, including Polish `few` and `many`, French `many` for millions, and Arabic's six forms
- the server's own formatting checked against the browser: each plural category against `Intl.PluralRules`, and each price, number, and date against `Intl.NumberFormat` and `Intl.DateTimeFormat`, down to narrow no-break spaces and right-to-left marks
- `view::share` for per-request strings, the session, cookies set with `visit(...).cookie(...)`, and `Redirect::back()` after a switch
- validation messages with translated field names, old input, and errors that keep the language they were made in
- `dir="rtl"`: computed direction, mirrored navigation, logical margins, a left-to-right email field, a mirrored arrow, and no horizontal overflow

## What it can't test

The test browser sends no `Accept-Language` header, and no step can add one, so the browser's language never decides. `locale::the_test_browser_sends_no_language` shows it.

## Running

```shell
cargo test --test browser
```

The suite has 121 tests.
