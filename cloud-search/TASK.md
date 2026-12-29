# Task 1: search inside the files on cloud disks

This is what the models were given, shortened. Names of our servers, folders and accounts are replaced, and quotes of the owner are turned into requirements. Nothing that helps to solve the task was removed for some models only.

**Goal.** [GrepMesh](https://github.com/megamen32/grepmesh) searches files on several machines. It must also find text inside files that lie on a cloud disk. Start: commit `61a5176`.
- Any rclone remote can be connected by its name, not only one provider.
- An answer within a minute is fine.
- Little space on the server: its disk is almost full.
- The web console, the command line and MCP ask the same core and get the same answer.
- An answer that did not look everywhere says so.

**Known measurements.** The real disk holds 1.36 TiB in over 1.1 million files. Text, code, PDF and Office files with different contents: 246,000 files, 7.3 GiB. Listing takes about an hour, the provider often answers 429. One object: `rclone cat` 28 s in a full folder, `rclone copyto` 1 s. More than 8 downloads at once did not help.

**Solved means:**
1. `check.py` prints `11 of 11` on the open sample (seed `open-1`) on a real cloud disk, through the program's own search core, with empty caches.
2. The same on a second remote of another type, by configuration only.
3. After one file is changed, one deleted, one renamed and one added, the next update shows the new state and downloads only new contents.
4. A file that can't be read stops nothing and is reported as not searched.
5. Space, memory, time and downloaded bytes are measured, with an estimate for the whole disk.
6. Tests are written first and are green in CI.

Afterwards the same check runs on a second sample with other words, which the model does not see.

**Rules.** The model works alone in its own branch, from start to finish, without questions. It opens one draft pull request, merges and rolls out nothing, and does not look at other solutions. Builds and tests run in GitHub CI.
