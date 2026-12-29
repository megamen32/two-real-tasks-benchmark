"""The simplest program check.py can ask: reads every file of a local folder. An example of the answer format, not a solution.
plain_search.py '{"query": "...", "regex": false, "path": "/folder"}'"""
import json, os, re, sys, zipfile


def text(path):
    """Text of a file; a DOCX is unpacked. Raises when the file is broken."""
    if path.endswith(".docx"):
        return re.sub(r"<[^>]+>", " ", zipfile.ZipFile(path).read("word/document.xml").decode())
    return open(path, "rb").read().decode("utf-8", "ignore")


def search(request):
    pattern = re.compile(request["query"] if request["regex"] else re.escape(request["query"]), re.I)
    found, unread = [], []
    for folder, _, names in os.walk(request["path"]):
        for path in (os.path.join(folder, n) for n in names):
            try:
                if pattern.search(text(path)):
                    found.append(path)
            except zipfile.BadZipFile:
                unread.append(path)
    return {"paths": sorted(found), "complete": True, "not_searched": sorted(unread)}


if __name__ == "__main__":
    print(json.dumps(search(json.loads(sys.argv[-1])), ensure_ascii=False))
