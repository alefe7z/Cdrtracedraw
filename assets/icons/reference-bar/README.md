# Toolbar artwork

CD Draw embeds individual transparent PNGs from `png/`. The source for
the horizontal bar glyphs is the owner's supplied capture where it shows
the corresponding control. Other controls use artwork from the editable
SVG files on the 24-unit grid. Embedded images are 192 x 192 and are
resized and cached at the physical display size.

White marks use the caller's theme colour. Green, cyan and red are
optional accents. Disabled controls and monochrome mode use the caller's
colour throughout.
