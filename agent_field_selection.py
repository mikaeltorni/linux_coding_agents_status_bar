#!/usr/bin/env python3
"""Forward Agent Command Center's field queries to the Rust status-bar tools.

Agent Command Center runs ``python3 agent_field_selection.py toml-array AGENT
HOME``. Delete this file once it calls ``status-bar-tools field`` directly.
"""

import os
import sys
from pathlib import Path


def main() -> int:
    """Replace this process with ``status-bar-tools field`` and the same arguments.

    Parameters: none.
    Returns: 1 when the tools are not built; otherwise it does not return.
    """
    print(f"argv={sys.argv}", file=sys.stderr)
    tools = Path(__file__).resolve().parent / "target/release/status-bar-tools"
    if not os.access(tools, os.X_OK):
        print(f"{tools} is not built; run install.sh first", file=sys.stderr)
        return 1
    os.execv(tools, [str(tools), "field", *sys.argv[1:]])


if __name__ == "__main__":
    sys.exit(main())
