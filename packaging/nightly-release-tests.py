#!/usr/bin/env python3
"""This fork packages locally; it does not install GitHub release workflows."""
from pathlib import Path
import unittest


class ReleaseAutomationPolicy(unittest.TestCase):
    def test_no_github_workflows_are_installed(self):
        workflows = Path(__file__).resolve().parents[1] / ".github" / "workflows"
        installed = sorted(str(path.relative_to(workflows)) for path in workflows.rglob("*")
                           if path.suffix.lower() in {".yaml", ".yml"})
        self.assertEqual(installed, [], "GitHub workflows are intentionally removed")


if __name__ == "__main__":
    unittest.main()
