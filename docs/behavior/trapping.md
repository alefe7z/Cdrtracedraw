# Trapping

Effects > Trapping (`trapping.rs`, `flat_art.rs`).

- The selection's solid fills and outlines are cut to what is seen of each colour; where two meet, a strip of the lighter goes into the darker.
- The strip is filled with both colours mixed (the larger share of each ink), or, for spot colours or when asked, set to overprint.
- Pairs that share enough of one ink are left out.
- One group, one undo step; the art is not changed. Gradients, patterns and pictures are not trapped.
