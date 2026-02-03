#!/bin/bash

echo "=========================================="
echo "BASIC Interpreter Build Script"
echo "=========================================="
echo ""

# Check if Rust is installed
if command -v rustc &> /dev/null; then
    echo "✓ Rust compiler found: $(rustc --version)"
    echo ""
    
    echo "Building with rustc..."
    rustc -O basic_interpreter.rs -o basic
    
    if [ $? -eq 0 ]; then
        echo "✓ Build successful!"
        echo ""
        echo "Run the interpreter with: ./basic"
        echo ""
        
        # Check file size
        if [ -f "basic" ]; then
            SIZE=$(du -h basic | cut -f1)
            echo "Binary size: $SIZE"
        fi
    else
        echo "✗ Build failed!"
        exit 1
    fi
elif command -v cargo &> /dev/null; then
    echo "✓ Cargo found: $(cargo --version)"
    echo ""
    
    echo "Building with cargo..."
    cargo build --release
    
    if [ $? -eq 0 ]; then
        echo "✓ Build successful!"
        echo ""
        echo "Run the interpreter with: ./target/release/basic"
        echo "Or use: cargo run --release"
        echo ""
        
        # Check file size
        if [ -f "target/release/basic" ]; then
            SIZE=$(du -h target/release/basic | cut -f1)
            echo "Binary size: $SIZE"
        fi
    else
        echo "✗ Build failed!"
        exit 1
    fi
else
    echo "✗ Rust is not installed!"
    echo ""
    echo "To install Rust, visit: https://rustup.rs/"
    echo "Or run: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    echo ""
    exit 1
fi

echo ""
echo "=========================================="
echo "Quick Start"
echo "=========================================="
echo ""
echo "1. Run the interpreter:"
echo "   ./basic"
echo ""
echo "2. Try loading a sample program:"
echo "   > LOAD fibonacci.bas"
echo "   > LIST"
echo "   > RUN"
echo ""
echo "3. Or create your own program:"
echo "   > 10 PRINT \"Hello, World!\""
echo "   > 20 END"
echo "   > RUN"
echo ""
