# Python + WASM Integration

> Researched: 2026-01-06

## Overview

You asked about using WASM to avoid Python in HA integrations. Here's what's possible.

## Python WASM Runtimes

Python 3.11+ can load and execute WASM modules via several libraries:

| Library                                                        | Description               | Maturity     |
| -------------------------------------------------------------- | ------------------------- | ------------ |
| [wasmer-python](https://github.com/wasmerio/wasmer-python)     | Wasmer runtime bindings   | Production   |
| [wasmtime-py](https://github.com/bytecodealliance/wasmtime-py) | Wasmtime runtime bindings | Production   |
| [pywasm](https://github.com/pywasm/pywasm)                     | Pure Python interpreter   | Experimental |

### Example: Calling Rust WASM from Python

```python
from wasmer import engine, Store, Module, Instance

# Load WASM module compiled from Rust
store = Store()
module = Module(store, open('network_processor.wasm', 'rb').read())
instance = Instance(module)

# Call exported function
result = instance.exports.process_devices(device_data)
```

## HA Integration Architecture with WASM

```
┌─────────────────────────────────────────┐
│ Home Assistant Core (Python)            │
│                                         │
│  ┌─────────────────────────────────┐   │
│  │ custom_components/casa_katz/    │   │
│  │                                 │   │
│  │  __init__.py  ← Thin Python     │   │
│  │       │          wrapper        │   │
│  │       ▼                         │   │
│  │  network_processor.wasm         │   │
│  │  (Compiled from Rust)           │   │
│  └─────────────────────────────────┘   │
└─────────────────────────────────────────┘
```

## Limitations

### 1. No Direct HA API Access from WASM

WASM modules are sandboxed. They can't directly call:

- HA's async event loop
- Entity registries
- Config entries
- Service handlers

The Python wrapper must handle all HA interactions and pass data to WASM.

### 2. Async Complexity

HA integrations are heavily async (`async def`). WASM calls are synchronous. You'd need:

```python
import asyncio
from concurrent.futures import ThreadPoolExecutor

executor = ThreadPoolExecutor(max_workers=1)

async def process_in_wasm(data):
    loop = asyncio.get_event_loop()
    return await loop.run_in_executor(executor, wasm_instance.process, data)
```

### 3. No Known Precedent in HA Ecosystem

I found **no existing HA integrations** using WASM. This would be novel territory.

### 4. Build Complexity

You'd need:

- Rust toolchain with `wasm32-unknown-unknown` target
- WASM optimization (wasm-opt)
- Python bindings generation
- CI/CD for multi-target builds

## Verdict: Probably Not Worth It for Integrations

The overhead of maintaining a Python↔WASM bridge outweighs the benefits for most integrations. The Python wrapper still needs to:

- Handle config flows
- Register entities
- Manage state updates
- Handle HA events

By the time you've done that, the actual "business logic" that could run in WASM is minimal.

## Better Alternative: Add-on + Thin Integration

```
┌──────────────────────┐     ┌─────────────────────┐
│ Add-on (TypeScript)  │────▶│ Integration (Python)│
│                      │HTTP │                     │
│ - All business logic │     │ - Entity registration│
│ - Report generation  │◀────│ - State forwarding  │
│ - Data processing    │     │ - Service calls     │
└──────────────────────┘     └─────────────────────┘
```

The Python integration becomes a ~100-line wrapper that:

1. Calls your add-on's HTTP API
2. Creates entities from the response
3. Forwards service calls to the add-on

This is a **common pattern** in the HA ecosystem (see: Frigate, Zigbee2MQTT, etc.)

## If You Still Want WASM

For dashboard cards (frontend), WASM makes more sense:

```typescript
// Custom card loading Rust WASM for visualization
import init, { render_topology } from "./network_viz_bg.wasm";

class NetworkTopologyCard extends HTMLElement {
  async connectedCallback() {
    await init();
    const svg = render_topology(this.deviceData);
    this.innerHTML = svg;
  }
}
```

This is how tools like Figma use WASM — compute-heavy rendering in the browser.

## References

- [wasmer-python](https://github.com/wasmerio/wasmer-python)
- [wasmtime-py](https://github.com/bytecodealliance/wasmtime-py)
- [Rust WASM book](https://rustwasm.github.io/docs/book/)
