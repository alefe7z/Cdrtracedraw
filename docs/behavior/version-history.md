# Version history

File > Version History, File > Keep a Version Now (`version_history.rs`).

- Each save keeps a copy of the file in the settings folder, `versions/<hash of the path>/`, with a list (`versions.json`). A copy equal to the last one is not kept.
- `settings.backup.versions` (20) copies without a note; the oldest go first. Copies with a note stay until deleted. 0 keeps none on saving.
- Open: a new drawing. Go back: the file as it is is kept first, then the version takes its place and is opened again.
- The versions belong to the path: a file moved or renamed outside the program starts a new history.
