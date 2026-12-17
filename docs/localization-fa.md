# Persian (Farsi) UI catalog

Persian is offered as **فارسی** (`fa`). Regional tags such as `fa-IR` and `fa_IR.UTF-8`
select it through the existing locale matcher, and English remains the source and fallback.
The chrome mirrors right to left, as for Arabic, Hebrew and Urdu (`text/direction.rs`); panel
interiors, dialogs, menu rows and document tabs stay left to right, as for every right-to-left
language.

The catalog is `locales/fa/photocraft.tsv` in [storytold/craft-i18n][craft-i18n], beside the
shared `locales/fa/common.tsv` WordCraft's contributor wrote first. It holds PhotoCraft's own
rows — every key `cargo xtask i18n-report` measures, the catalogs' dynamic labels and the plural
messages (2,682 rows) — and an override only where a shared row needs PhotoCraft's wording (the Character
panel's `Persian` key, for instance, which the shared catalog also has). Persian is written
in Arabic script with پ چ ژ گ; the on-demand font stack's `Arab` candidates cover it, so no font
is bundled for it.

## Terminology

Photo terms follow what Farsi Adobe Photoshop tutorials write; UI verbs and menu words follow
shipped Farsi interface catalogs and the everyday words Iranian users read. Every row was written
from the plain meaning of the English text; no proprietary localization was consulted.

| English | فارسی |
|---|---|
| Layer / Layers | لایه / لایه‌ها |
| Layer Mask | ماسک لایه |
| Clipping Mask | ماسک برشی |
| Vector Mask | ماسک برداری |
| Blend Mode | حالت ترکیبی |
| Opacity | شفافیت |
| Canvas Size | اندازه بوم |
| Image Size | اندازه تصویر |
| Smart Object | شیء هوشمند |
| Adjustment Layer | لایه تنظیمات |
| Rasterize | تبدیل به رستر |
| Undo / Redo | واگرد / انجام دوباره |
| Preferences | تنظیمات |
| Filters | فیلترها |
| Brush | قلم‌مو |
| File | فایل |
| Help | راهنما |

Terms Farsi users also see in Latin in tutorials stay Latin where the catalog gives no better
word (OpenType, PSD, ICC). Where two words are equally current, the catalog keeps one per
concept, and for a UI word it follows the shared `common.tsv`, which a native Persian speaker
wrote and reviewed: ضربه (Stroke), پُرکننده (a fill layer) beside پُرکردن (the action), وضوح
(Sharpen), فضای کار (Workspace), راهنماها (Guides), and قلم for a text face (a brush is
قلم‌مو). Where no shared row decides, the catalog favours what Farsi tutorials and shipped
Farsi interfaces write: فایل (not پرونده), راهنما (not کمک), فیلترها (not پالایه‌ها),
تنظیمات (not ترجیحات), انجام دوباره (not انجام مجدد or ازنو).

**Words a reviewer may still change.** Real Farsi tutorials write راهنما for Photoshop's Help
menu, while KDE's Farsi UI (a native team's choice) says کمک; both are understood. Farsi
Photoshop tutorials keep a few Photoshop words in English (Curves, Levels, Feather); this
catalog translates them (منحنی‌ها, سطح‌ها, نرم‌کردن لبه).

**Native Persian speaker review is requested before merge and has not been received.** Please
check the terminology, the long help and status texts, the counted nouns and the natural wording.

## Script and numbers

- Keheh **ک** (U+06A9) and yeh **ی** (U+06CC), never the Arabic ك and ي.
- ZWNJ (U+200C) inside compounds: لایه‌ها, بزرگ‌نمایی, قلم‌مو, جای‌گذاری.
- Persian digits (۰۱۲۳…) and ٪ in the catalog's own text.
- Counting placeholders are the exception: `{n}` is filled in by `craft_i18n` in ASCII digits
  (`i18n.rs`, `trn`), so a count reads `3 لایه`. Making it Persian digits is a runtime change in
  craft-libs, not a catalog one.

## Plurals

CLDR gives `fa` two cardinal categories, `one` and `other`, and `one` covers 0 as well as 1
(0, 1 → one; 2, 11, 100 → other). Counted nouns stay singular after a numeral (`۳ لایه`), so most
rows repeat one form. `counts_pick_the_same_plural_form_as_before` in
`crates/ui-egui/src/i18n/tests.rs` pins the choice.

## Validation and limits

craft-i18n's checker (`cargo test -p craft-i18n-tests --test locales`) passes on the catalog:
placeholders and a trailing `…` match the source, and no row repeats the shared catalog's
wording, and a test (`persian_catalog_parses_whole`) fails if any row is one craft-i18n would
skip silently. `cargo xtask i18n-report` measures 2,751 of 2,751 keys (100%) for `fa`. This does not cover engine
error, status and parameter-help messages, which stay English, so Persian is `partial`; there is
no Farsi spell check (only `en_US` and `de` dictionaries are bundled); and dates stay Gregorian.

[craft-i18n]: https://github.com/storytold/craft-i18n

## What the web check found (2026-12-16)

Checked against Farsi Photoshop tutorials written by Iranian authors and against the Farsi
interface catalogs installed on a development machine (`/usr/share/locale/fa`, 196 files; KDE's
menus say `&پرونده` for *File*, `&کمک` for *Help*, `واگرد` and `انجام دوباره` for *Undo* and
*Redo*):

- Confirmed: لایه, لایه تنظیمات, شیء هوشمند, گرادینت, هایلایت, آلفا, رنگ پیش‌زمینه,
  لغو انتخاب, کنتراست, رنگ/اشباع, Curves and Levels, Select and Mask, Smart Filter, and
  راهنما for Photoshop's Help menu (what `rahagfx.com` and other Farsi tutorials write).
- Where a tutorial keeps a Photoshop word in Latin that the shared catalog translates, the
  shared wording is kept: براش → قلم‌مو (`Brush Size`).
- Replaced with the shared catalog's wording after the check: ضربه for Stroke (it had been
  خط دور), فضای کار for Workspace, وضوح for Sharpen, پرکننده for a fill layer, راهنماها for
  Guides, and انجام دوباره for Redo (the shared `Redo` row reads ازنو, but a catalog that
  writes `@id` rows takes labels from the English, so this row decides).
- Contested, left as they are and recorded for the reviewer: فایل against پرونده (*File*;
  tutorials say فایل) and راهنما against کمک (*Help*); تنظیمات for Preferences is what both
  the shared catalog and tutorials use, where `ترجیحات` appears only in older interfaces.

What the web cannot settle: whether a term reads naturally in a menu rather than in prose, and
whether a translator would keep Curves/Levels/Feather in Latin inside a translated menu. That
is the native review above.
