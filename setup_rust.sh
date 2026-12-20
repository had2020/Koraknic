#!/bin/bash
#
# setup.sh - Rust and Cargo installation script
# Checks for existing Rust/Cargo installation and installs if needed
#

set -e

echo "=== Checking for existing Rust/Cargo installation ==="

# Check if Cargo is installed (more reliable than rustc check)
if command -v cargo &> /dev/null; then
    CARGO_VERSION=$(cargo --version)
    echo "✓ Cargo is already installed: $CARGO_VERSION"
    CARGO_INSTALLED=1
else
    echo "ℹ Cargo not found, proceeding with installation..."
    CARGO_INSTALLED=0
fi

# Check if rustc is installed
if command -v rustc &> /dev/null; then
    RUSTC_VERSION=$(rustc --version)
    echo "✓ Rustc is already installed: $RUSTC_VERSION"
    RUSTC_INSTALLED=1
else
    echo "ℹ Rustc not found, proceeding with installation..."
    RUSTC_INSTALLED=0
fi

# If both are installed, we're done
if [ "$CARGO_INSTALLED" -eq 1 ] && [ "$RUSTC_INSTALLED" -eq 1 ]; then
    echo ""
    echo "=== Rust and Cargo are already installed ==="
    echo "Installation complete!"
    exit 0
fi

echo ""
echo "=== Installing Rust via rustup ==="

# Check for existing rustup installation
if [ -f "$HOME/.rustup/env" ]; then
    echo "ℹ Found existing rustup installation, updating..."
    source "$HOME/.rustup/env"
fi

# Check if rustup is installed
if [ -f "$HOME/.cargo/rustup.sh" ]; then
    echo "ℹ rustup found at $HOME/.cargo/rustup.sh"
    source "$HOME/.cargo/env" 2>/dev/null || true
    
    # Check if rustup-init is available
    if [ -f "$HOME/.cargo/rustup-init" ]; then
        echo "ℹ rustup-init found, using existing installation..."
        CARGO_HOME="$HOME/.cargo"
        RUSTUP_HOME="$HOME/.rustup"
        export PATH="$CARGO_HOME/bin:$PATH"
        export PATH="$CARGO_HOME/env"
        export PATH="$CARGO_HOME/bin"
        export PATH="$CARGO_HOME/bin"
        
        echo "✓ Existing Rustup installation detected"
    else
        echo "ℹ Installing rustup from scratch..."
        curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
    fi
else
    echo "ℹ Installing rustup from scratch..."
    curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
fi

# Source the environment
source "$HOME/.cargo/env"

echo ""
echo "=== Rust and Cargo installation complete ==="
echo ""
echo "Installed versions:"
echo "  Rustc: $(rustc --version)"
echo "  Cargo: $(cargo --version)"
echo ""
echo "To start using Rust, run:"
echo "  source \$HOME/.cargo/env"
echo ""
echo "Or add to your shell profile:"
echo ""
echo "  # ~/.bashrc or ~/.zshrc"
echo "  source \$HOME/.cargo/env"
echo ""
