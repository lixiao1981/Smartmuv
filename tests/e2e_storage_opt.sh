#!/bin/bash
set -e

# Build
cargo build -p smartmuv-cli

# Create fixture
mkdir -p tests/fixtures
cat > tests/fixtures/opt_input.json <<EOF
[
  {
    "id": "var1",
    "bit_size": 128,
    "alignment": 16,
    "read_freq": 100,
    "write_freq": 10,
    "affinity_group": 0,
    "is_pinned": false,
    "pinned_slot": null,
    "pinned_offset": null
  },
  {
    "id": "var2",
    "bit_size": 128,
    "alignment": 16,
    "read_freq": 100,
    "write_freq": 10,
    "affinity_group": 0,
    "is_pinned": false,
    "pinned_slot": null,
    "pinned_offset": null
  }
]
EOF

# Run optimize
./target/debug/smartmuv-cli optimize --input tests/fixtures/opt_input.json
