# Toolbar artwork

CD Draw embeds the standalone SVGs listed in the artwork! macro in
apps/tracedraw/src/ui/reference_icons.rs. Use a 24 × 24 viewBox and
outline text as paths. The historical png/ files are unused by this renderer.
No PNG generation step is needed.

Use #ffffff for theme ink and #00ff00, #00ffff or #ff0000 for optional
green, cyan or red accents. Disabled controls and monochrome mode use
the caller's colour throughout. resvg rasterizes on cache misses at
physical pixel size. The painter aligns both texture edges to pixels.
