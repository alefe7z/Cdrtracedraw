# Vary Values

`apps/tracedraw/src/ui/vary_values.rs`.

- One value, first and last amount, even steps over the selected objects or
  the members of the one selected group, in the order chosen. One undo step.
- Sizes, scale and turn work about each object's own centre. Hue, saturation
  and brightness change the fill's colours only; outline width skips objects
  without an outline, font size skips everything but text.
