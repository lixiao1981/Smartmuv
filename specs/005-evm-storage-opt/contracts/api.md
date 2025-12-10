# API Contracts: SmartMuv-EVM Storage Optimization

## 1. Storage Analysis Report (`analysis_report.json`)

**Producer**: `StorageSniffer`
**Consumer**: `StaticSlotPacker` / User

```json
{
  "contracts": {
    "0x1234...": {
      "address": "0x1234...",
      "code_hash": "0xabcd...",
      "slots": {
        "0x0": {
          "slot_key": "0x0",
          "initial_value": "0x0",
          "final_value": "0x1",
          "access_count": 10,
          "read_count": 5,
          "write_count": 5,
          "first_access_pc": 120,
          "pattern": "ReadThenWrite",
          "is_cold_at_start": true
        }
      }
    }
  },
  "metadata": {
    "timestamp": "2025-12-10T12:00:00Z",
    "transaction_count": 50
  }
}
```

## 2. Optimization Input (`optimization_input.json`)

**Producer**: User / Parser
**Consumer**: `StaticSlotPacker`

```json
{
  "variables": [
    {
      "id": "MyContract.owner",
      "bit_size": 160,
      "alignment": 1,
      "read_freq": 100,
      "write_freq": 10,
      "affinity_group": 1,
      "is_pinned": false
    },
    {
      "id": "MyContract.isActive",
      "bit_size": 8,
      "alignment": 1,
      "read_freq": 100,
      "write_freq": 5,
      "affinity_group": 1,
      "is_pinned": false
    }
  ],
  "options": {
    "strategy": "FirstFitDecreasing",
    "respect_existing_layout": false
  }
}
```

## 3. Optimized Layout (`optimized_layout.json`)

**Producer**: `StaticSlotPacker`
**Consumer**: User / Refactoring Tool

```json
{
  "layout": {
    "MyContract.owner": {
      "slot": "0x0",
      "offset": 0,
      "bit_size": 160
    },
    "MyContract.isActive": {
      "slot": "0x0",
      "offset": 160,
      "bit_size": 8
    }
  },
  "stats": {
    "total_slots": 1,
    "packing_efficiency": 0.65625,
    "estimated_gas_savings": 2100
  }
}
```
