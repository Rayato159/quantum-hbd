# Quantum HBD in Rust Bevy 🦀

A visually stunning interactive Bevy application that simulates quantum wavefunction collapse as a birthday. Watch particles dance in superposition, then collapse into a beautiful birthday message.

## 🎮 How to Play

1. **Launch the application** - Watch particles float in quantum superposition
2. **Press SPACE** - Trigger wavefunction collapse animation
3. **Enjoy the greeting** - See the birthday message

## 🚀 Quick Start

```bash
# Clone the repository
git clone https://github.com/Rayato159/quantum-hbd.git
cd quantum-hbd

# Run the application
cargo run
```

## 🧬 Physics & Mathematics

### Quantum Superposition
The particles simulate the wavefunction **ψ(x,t)** before measurement:

```
x(t) = A·sin(ωt + φₓ)
y(t) = A·cos(0.7ωt + 1.3φᵧ)
```

Where:
- `A` = amplitude
- `ω` = angular frequency
- `φ` = phase

### Wavefunction Collapse
When you press SPACE, the system undergoes measurement
