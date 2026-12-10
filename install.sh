#!/bin/sh
set -eu
python -m venv .venv
. .venv/bin/activate
pip install -e .
echo installed bodycam-tool-2026
# rbj8-a3e6
