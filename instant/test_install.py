import unittest

from install_tests import with_module, with_opened

OLD = """pub(super) fn reopened(directory: &P, owner: &Arc<Owner>, claude: &Arc<Claude>) -> App {
    let host = WorkflowHost {
        create: owner.clone(),
        deliver: owner.clone(),
    };
}
fn other() { create: owner.clone() }
"""


class Install(unittest.TestCase):
    def test_helper_is_split_out_once_and_nothing_else_changes(self):
        new = with_opened(OLD)
        self.assertIn("create: port.clone(),\n        deliver: port,", new)
        self.assertTrue(new.endswith("fn other() { create: owner.clone() }\n"))
        self.assertEqual(with_opened(new), new)

    def test_module_is_named_once(self):
        new = with_module("mod a;\n")
        self.assertEqual(new.count("mod bench_tests;"), 1)
        self.assertEqual(with_module(new), new)


if __name__ == "__main__":
    unittest.main()
