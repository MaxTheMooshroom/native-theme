<!-- modeled after the readme for `native-theme-egui` -->

# native-theme-slint

`native-theme-slint` themes a [slint](https://slint.dev) application from a
[`native-theme`](https://crates.io/crates/native-theme) theme: the OS's own,
read at run time, or one of native-theme's bundled presets. One call gives
every widget the theme's colours, strokes, radii, spacing and text sizes
with no further code. The values that belong to one kind of widget — an
input's border, a checkbox's checked fill, a menu's items — reach the widgets
the application puts in that widget's role scope:
A top-level slint `Window` component `ThemedWindow` adds a single property
`theme` that holds a `ResolvedTheme` from `native-theme`. This theme can then
be used to style any widget or other type of component.

The companion crate
[`native-theme-slint-components`](../native-theme-slint-components/README.md)
adds additional `slint` widgets and other components that are styled by the
`ThemedWindow`.

## What it does


