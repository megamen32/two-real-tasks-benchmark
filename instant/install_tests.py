"""install_tests.py CLONE: puts bench_tests.rs into a clone of agent-herder, at the start commit or at a solution."""
import pathlib, re, sys

FOLDER = "crates/herder/src/workflows/autopilot"
# The tests need the application with any port behind it. A solution may already have this helper, the start commit has not.
OPENED = '''    opened(directory, owner.clone(), claude)
}

/// The application whose calls go to `port`.
pub(super) fn opened(directory: &std::path::Path, port: Arc<dyn ApplicationPort>, claude: &Arc<Claude>) -> WorkflowApplication {
    let host = WorkflowHost {'''


def with_opened(source):
    """The helper file with `opened` split out of `reopened`. Pure."""
    if "fn opened(" in source:
        return source
    head, name, rest = source.partition("pub(super) fn reopened(")
    body, end, tail = rest.partition("\n}\n")
    body = body.replace("    let host = WorkflowHost {", OPENED, 1)
    body = body.replace("create: owner.clone()", "create: port.clone()", 1).replace("deliver: owner.clone()", "deliver: port", 1)
    return head + name + body + end + tail


def with_module(source):
    line = "mod bench_tests;"
    return source if line in source else source.rstrip("\n") + "\n\n#[cfg(test)]\n" + line + "\n"


if __name__ == "__main__":
    folder = pathlib.Path(sys.argv[1]) / FOLDER
    for name, change in (("chat_delivery_e2e_tests.rs", with_opened), ("mod.rs", with_module)):
        path = folder / name
        path.write_text(change(path.read_text()))
    (folder / "bench_tests.rs").write_text((pathlib.Path(__file__).parent / "bench_tests.rs").read_text())
