"""check_update.py FOLDER ROOT UPDATE_COMMAND -- ASK_COMMAND... : changes, deletes, renames and adds one file in FOLDER,
runs UPDATE_COMMAND (one shell line, "true" when nothing is needed) and asks whether the search shows the new state.
FOLDER is a sample on this machine, ROOT the name the search uses for it (for example an rclone alias of FOLDER).
How many bytes the update downloaded must be read from the program's own report. FOLDER is changed: use a copy."""
import pathlib, subprocess, sys

from check import ask


def plan(names, first_lines):
    """What the search must find after the change: [(what, query, paths)]. Pure."""
    changed, deleted, renamed = names
    return [("changed", "changedword one", [changed]), ("added", "addedword two", ["added.txt"]),
            ("old text is gone", first_lines[0], []), ("deleted", first_lines[1], []),
            ("renamed", first_lines[2], ["notes/renamed file.md"])]


def change(folder):
    # copy-two.md has the same text as two other files, so its text would still be found.
    files = [p for p in sorted(folder.glob("notes/*.md")) if p.name != "copy-two.md"][:3]
    names, lines = [str(p.relative_to(folder)) for p in files], [p.read_text().splitlines()[0] for p in files]
    files[0].write_text("changedword one\n")
    files[1].unlink()
    files[2].rename(folder / "notes/renamed file.md")
    (folder / "added.txt").write_text("addedword two\n")
    return plan(names, lines)


def main(folder, root, update, _, *command):
    folder, root, good = pathlib.Path(folder), root.rstrip("/"), 0
    def update_now(): subprocess.run(update, shell=True, check=True)
    update_now()
    expected = change(folder)
    update_now()
    for what, query, paths in expected:
        found = set(ask(list(command), {"query": query, "regex": False, "path": root})["paths"])
        ok = found == {root + "/" + p for p in paths}
        good += ok
        print("%-4s %s %s" % ("ok" if ok else "FAIL", what, "" if ok else sorted(found)))
    print("%d of %d" % (good, len(expected)))
    return good != len(expected)


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
