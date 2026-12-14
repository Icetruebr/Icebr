# Save and installation safety policy

## Objective

Keep the user's current VODKA installation and Chapter 2 progress safe while ICEBR is developed and evaluated.

## Rules

1. Do not uninstall, overwrite, move, or modify the working VODKA installation as part of ICEBR development.
2. Before any migration test, create a backup using VODKA's own backup feature and verify that the backup operation completed.
3. Keep the original VODKA save data untouched. Do not use it as a test fixture.
4. ICEBR must use a separate writable data directory, cache directory, settings file, and logs wherever the upstream runtime supports those locations.
5. Do not assume that uninstalling a launcher preserves saves. Uninstall behavior depends on the installer and its cleanup rules; a verified backup is the safety net.
6. Never automatically import, rewrite, or delete saves. Any future import/restore flow must be explicit, create a pre-import backup, and validate the result before offering cleanup.
7. Do not claim save compatibility until a copy has been imported and verified without changing the original.
8. Preserve the upstream save format and recovery mechanisms. Do not invent a proprietary ICEBR save format.

## Migration acceptance checklist

- [ ] VODKA backup created successfully.
- [ ] Backup location and timestamp recorded by the user.
- [ ] Original VODKA save remains untouched.
- [ ] ICEBR data/cache/settings paths are confirmed separate.
- [ ] Import is performed only from a copy.
- [ ] Imported save is validated in-game.
- [ ] Original VODKA installation remains launchable.
- [ ] Rollback path is documented before any cleanup.

Until every relevant check passes, VODKA remains the known-good installation and ICEBR is a separate test build.
