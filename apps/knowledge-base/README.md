# Knowledge base

The documentation of Lantern, a feature-flag service: articles for two versions, with addresses, tables, code blocks, footnotes, figures with fallbacks, glossary tooltips, and collapsible sections, a table of contents for each article, a version select, and a search that marks what it found. Some articles are HTML files with the whitespace an editor leaves between tags, and the others are built in Rust with none.

## What it stresses

- what `assert_see` and `assert_see_in` count as the text a reader sees: lines, cells, and list items with nothing between their tags, footnote marks, text split by `<mark>`, `<b>`, and `<wbr>`, and `<pre>` with tabs and newlines
- characters that look alike or show nothing: no-break, thin, and zero-width spaces, soft hyphens, direction marks, curly quotes, ligatures, decomposed accents, emoji sequences, and case beyond ASCII (`ß`, `İ`, `Σ`)
- text that's on the page and hidden: `content-visibility`, `hidden="until-found"`, closed `<details>`, dialogs, popovers, templates, `opacity: 0`, clipped and off-screen text, `font-size: 0`, an ellipsis, a line clamp, a sticky header, a carousel
- visibility through ancestors: a visible child of a `visibility: hidden` parent, `display: contents`, and text that overflows a parent of no size
- fallback text of `<canvas>`, `<video>`, `<audio>`, `<iframe>`, `<object>`, `<meter>`, and `<progress>`, SVG `<title>`, `alt` text, `::before` content, and what selects, inputs, and text areas hold
- `assert_see_in` and `assert_dont_see_in` on several elements and hidden children, and `assert_see_nothing_in` and `assert_see_anything_in` on whitespace, comments, scripts, and generated text
- `page.content()`, `page.text()`, and the four source assertions: how the browser writes back the doctype, attributes, entities, and comments, what scripts add, shadow roots, the mark a step leaves, and a 200 KB article
- `assert_title` and `assert_title_contains` with entities, whitespace, a no-break space, emoji, a title that follows the fragment, no title, and an SVG `<title>`
- links of a table of contents whose labels are also CSS, such as `C++ SDK`, `FAQ (new)`, `#hashtag`, and `example.com`
- searching, following a result, switching version, opening sections, and going to a footnote and back

## Running

```shell
cargo test --test browser
```

The suite has 70 tests.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `lines::a_line_break_separates_the_lines_of_a_minified_address`, `lines::minified_cells_items_and_blocks_are_separate_words` | Text on both sides of a `<br>`, a block, or a table cell read as one word |
| `characters::characters_that_show_nothing_dont_split_a_word` | A character that shows nothing split the word around it |
| `characters::a_decomposed_accent_reads_as_its_letter`, `characters::a_part_of_a_greek_word_in_capitals_is_found`, `characters::text_is_found_by_the_letters_it_shows` | Text wasn't found by its letters when their case or form differed beyond ASCII |
| `figures::fallback_text_isnt_seen_while_its_figure_shows`, `figures::a_text_area_doesnt_show_text_that_was_replaced` | Fallback text counted as visible, and so did the first text of a text area after it was replaced |
| `hidden::a_toast_that_has_faded_out_isnt_seen` | Text with `opacity: 0` counted as visible |
| `hidden::text_that_an_ancestor_clips_away_isnt_seen` | Text that an ancestor clips away counted as visible |
| `scope::an_element_that_shows_nothing_holds_nothing_to_see` | `assert_see_nothing_in` counted hidden text and the source of a script |
| `contents::a_link_with_a_hidden_badge_is_found_by_the_text_it_shows` | A link or button that holds hidden text wasn't found by the text it shows |
| `source::the_source_keeps_the_comments_around_the_html_element` | The source left out the comments before and after the `<html>` element |
| `source::a_step_leaves_no_mark_on_its_element` | A step left its mark on its element |
| `flows::a_click_follows_a_button_that_moves_when_the_pointer_leaves_a_hint` | A click landed beside its element when moving the pointer changed the layout |

## Behaviour to know

These tests state what the framework does where a reader could expect something else.

| Test | What happens |
| --- | --- |
| `hidden::text_that_is_clipped_moved_away_or_painted_over_still_counts_as_seen` | Text for screen readers only (`clip-path: inset(50%)`), text at `left: -9999px`, text the colour of its background, and text at `font-size: 0` are seen. |
| `hidden::text_cut_off_by_an_ellipsis_or_a_line_clamp_is_seen_in_full` | The part that an ellipsis or a line clamp cuts off is seen. |
| `hidden::a_heading_under_the_sticky_header_is_still_seen` | Text behind another element is seen. |
| `figures::text_that_overflows_an_element_without_a_size_isnt_seen` | Text that a reader sees isn't seen when its element has no width or height and lets it overflow. |
| `figures::text_from_an_attribute_or_a_style_sheet_isnt_seen` | The `alt` text of an image that didn't load, `::before` content, list numbers, and the marks of `<q>` aren't seen. |
| `figures::a_field_shows_its_label_and_not_what_it_holds` | The chosen option of a closed select and the value of an input aren't seen. The options of a list box are. |
| `characters::curly_quotes_arent_straight_ones` | `“on”` isn't seen as `"on"`, and `don’t` isn't seen as `don't`. |
| `characters::text_is_found_in_any_case_but_a_dotted_capital_i_isnt_a_plain_i` | "İstanbul" isn't seen as "istanbul" or "ISTANBUL". |
| `characters::an_emoji_is_found_whole_and_by_any_part_of_its_sequence` | A person of a family emoji, or a thumb without its skin tone, is seen. |
| `characters::text_is_compared_in_the_order_of_the_document_not_as_it_reads` | `<ruby>東<rt>とう</rt>京<rt>きょう</rt></ruby>` isn't seen as "東京". |
| `lines::an_empty_or_blank_needle_is_seen_on_any_page` | `assert_see("")` passes. |
| `scope::assert_dont_see_in_counts_text_that_is_hidden` | `assert_dont_see_in` fails on hidden text, as its docs say, so nothing asserts that an element doesn't show a text it holds. |
| `scope::the_first_match_decides_and_generated_text_doesnt_count` | `assert_see_nothing_in` and `assert_see_anything_in` read only the first element that matches. |
| `source::a_shadow_root_is_seen_and_isnt_in_the_source` | The source and `page.text` leave out shadow roots, which `assert_see` reads. |
| `source::the_text_of_an_element_includes_what_it_hides_and_its_scripts` | `page.text` returns hidden text and the source of scripts. |
| `titles::assert_title_takes_a_plain_space_for_another_character` | A no-break space in a title doesn't match a space, though it does in `assert_see`. |
| `contents::only_a_label_that_starts_like_a_selector_isnt_found_as_a_link` | `assert_dont_see_link("#hashtag")` passes while the link is on the page. |
| `contents::a_link_is_found_only_by_its_whole_text_in_its_own_case` | `assert_see_link` compares letter case, and `assert_see` doesn't. |
| `contents::a_click_on_a_label_takes_the_heading_and_a_press_takes_the_first_link` | `click` by text takes the first element that says it, which is the heading and not its link. |
