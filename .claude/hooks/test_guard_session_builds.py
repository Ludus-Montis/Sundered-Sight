"""Tests for guard_session_builds.py. Run: python3 -m unittest discover .claude/hooks"""

import json
import os
import subprocess
import sys
import unittest
from pathlib import Path

HOOK = Path(__file__).with_name("guard_session_builds.py")


def run_hook(command, remote=True):
    env = {k: v for k, v in os.environ.items() if k != "CLAUDE_CODE_REMOTE"}
    if remote:
        env["CLAUDE_CODE_REMOTE"] = "true"
    event = {"tool_name": "Bash", "tool_input": {"command": command}}
    return subprocess.run(
        [sys.executable, str(HOOK)], input=json.dumps(event), text=True,
        capture_output=True, env=env, check=False,
    ).returncode


class CloudSession(unittest.TestCase):
    def assert_blocked(self, command):
        self.assertEqual(run_hook(command), 2, command)

    def assert_allowed(self, command):
        self.assertEqual(run_hook(command), 0, command)

    def test_sim_scoped_commands_are_allowed(self):
        self.assert_allowed("cargo test -p game-sim")
        self.assert_allowed("cargo test -p game-sim spatial::distance")
        self.assert_allowed("cargo clippy --package game-sim --all-targets -- -D warnings")
        self.assert_allowed("cargo check -p=game-sim")

    def test_every_headless_crate_may_be_built(self):
        self.assert_allowed("cargo test -p quantities")
        self.assert_allowed("cargo test -p observation")
        self.assert_allowed("cargo test -p senses")
        self.assert_allowed("cargo test -p view -p perception -p api -p host")
        self.assert_allowed("cargo test -p form")
        self.assert_allowed("cargo test -p game")
        self.assert_allowed("cargo bench -p mesh-cases")
        self.assert_allowed("cargo test -p surface")
        self.assert_allowed("cargo bench -p surface")
        self.assert_allowed("cargo clippy -p game-sim -p quantities --all-targets -- -D warnings")

    def test_a_frontend_is_blocked_beside_a_headless_crate(self):
        self.assert_blocked("cargo test -p quantities -p bevy-client")
        self.assert_blocked("cargo test -p game -p bevy-client")
        self.assert_blocked("cargo test -p game -p sundered-sight")

    def test_unscoped_builds_are_blocked(self):
        self.assert_blocked("cargo test")
        self.assert_blocked("cargo build")
        self.assert_blocked("cargo check --all-targets")
        self.assert_blocked("cargo run -p bevy-client")
        self.assert_blocked("cargo clippy -p bevy-client")

    def test_workspace_wide_flags_are_blocked_even_with_sim(self):
        self.assert_blocked("cargo test -p game-sim --workspace")
        self.assert_blocked("cargo clippy --all -p game-sim")
        self.assert_blocked("cargo check --manifest-path engines/fyrox-spike/Cargo.toml")

    def test_a_heavy_build_hidden_in_a_chain_is_blocked(self):
        self.assert_blocked("cd crates && cargo test -p game-sim && cargo build")
        self.assert_blocked("cargo +1.97.1 build 2>&1 | tail")

    def test_non_compiling_cargo_commands_are_allowed(self):
        self.assert_allowed("cargo fmt --all --check")
        self.assert_allowed("cargo metadata --format-version 1")
        self.assert_allowed("cargo --version")

    def test_other_commands_are_allowed(self):
        self.assert_allowed("git status")
        self.assert_allowed("echo cargo build")

    def test_text_that_only_mentions_a_crate_is_allowed(self):
        self.assert_allowed("git commit -m 'ci: build it; cargo test -p bevy-client runs in CI'")
        self.assert_allowed('echo "next: cargo build -p bevy-client && cargo run -p bevy-client"')
        self.assert_allowed("printf '%s\\n' 'x; cargo clippy -p bevy-client'")
        self.assert_allowed("cat > run.sh <<'EOF'\ncargo test -p bevy-client\nEOF\nchmod +x run.sh")
        self.assert_allowed("git commit -F - <<'EOF'\nchore: x\n\nRun cargo build; then\n"
                            "cargo test -p bevy-client by hand.\nEOF")

    def test_a_crate_in_a_variable_assigned_earlier_is_resolved(self):
        self.assert_allowed('c=game-sim; cargo test -p "$c"')
        self.assert_blocked('c=bevy-client; cargo test -p "$c"')

    def test_an_assignment_in_a_child_shell_stays_there(self):
        self.assert_blocked("bash -c 'c=game-sim'; cargo test -p \"$c\"")

    def test_real_calls_are_still_blocked(self):
        self.assert_blocked('cargo test -p "$crate"')
        self.assert_blocked('for c in game-sim bevy-client; do cargo test -p "$c"; done')
        self.assert_blocked('echo "$(cargo build)"')
        self.assert_blocked("x=`cargo build -p bevy-client`")
        self.assert_blocked("bash -c 'cargo build'")
        self.assert_blocked("bash <<'EOF'\ncargo test -p bevy-client\nEOF")
        self.assert_blocked("CARGO_TARGET_DIR=/tmp/t cargo build")
        self.assert_blocked("(cd crates && cargo build)")
        self.assert_blocked("cat > msg <<'EOF'\nhello\nEOF\ncargo build -p bevy-client")


class LocalSession(unittest.TestCase):
    def test_everything_is_allowed_off_the_cloud(self):
        self.assertEqual(run_hook("cargo build --workspace", remote=False), 0)


if __name__ == "__main__":
    unittest.main()
