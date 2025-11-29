#!/bin/bash
set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Binary name
BINARY_NAME="db"
PROJECT_NAME="db"

# Detect OS
detect_os() {
    case "$(uname -s)" in
        Linux*)
            echo "linux"
            ;;
        Darwin*)
            echo "macos"
            ;;
        *)
            echo "unknown"
            ;;
    esac
}

# Determine install location
determine_install_path() {
    local os=$(detect_os)
    local install_path=""
    local use_sudo=false
    
    # Check if user wants system-wide installation
    if [ "${1:-}" = "--system" ] || [ "${1:-}" = "-s" ]; then
        install_path="/usr/local/bin"
        use_sudo=true
    else
        # User-local installation (preferred)
        case "$os" in
            linux|macos)
                install_path="$HOME/.local/bin"
                ;;
            *)
                install_path="$HOME/bin"
                ;;
        esac
    fi
    
    echo "$install_path|$use_sudo"
}

# Check if Rust is installed
check_rust() {
    if ! command -v cargo &> /dev/null; then
        echo -e "${RED}Error: Rust/Cargo is not installed.${NC}" >&2
        echo "Please install Rust from https://rustup.rs/" >&2
        exit 1
    fi
}

# Build the project
build_project() {
    echo -e "${YELLOW}Building ${PROJECT_NAME}...${NC}"
    if cargo build --release; then
        echo -e "${GREEN}Build successful!${NC}"
    else
        echo -e "${RED}Build failed!${NC}" >&2
        exit 1
    fi
}

# Install the binary
install_binary() {
    local install_info="$1"
    local install_path=$(echo "$install_info" | cut -d'|' -f1)
    local use_sudo=$(echo "$install_info" | cut -d'|' -f2)
    
    local source_binary="target/release/${BINARY_NAME}"
    local dest_binary="${install_path}/${BINARY_NAME}"
    
    # Check if source binary exists
    if [ ! -f "$source_binary" ]; then
        echo -e "${RED}Error: Binary not found at ${source_binary}${NC}" >&2
        echo "Please run 'cargo build --release' first." >&2
        exit 1
    fi
    
    # Create install directory if it doesn't exist
    if [ "$use_sudo" = "true" ]; then
        sudo mkdir -p "$install_path"
    else
        mkdir -p "$install_path"
    fi
    
    # Install the binary
    echo -e "${YELLOW}Installing ${BINARY_NAME} to ${install_path}...${NC}"
    if [ "$use_sudo" = "true" ]; then
        sudo cp "$source_binary" "$dest_binary"
        sudo chmod +x "$dest_binary"
    else
        cp "$source_binary" "$dest_binary"
        chmod +x "$dest_binary"
    fi
    
    # Verify installation
    if [ -f "$dest_binary" ] && [ -x "$dest_binary" ]; then
        echo -e "${GREEN}✓ ${BINARY_NAME} installed successfully to ${install_path}${NC}"
        
        # Check if install path is in PATH
        if [[ ":$PATH:" != *":${install_path}:"* ]]; then
            echo -e "${YELLOW}Warning: ${install_path} is not in your PATH.${NC}"
            echo "Add this line to your shell configuration file (~/.bashrc, ~/.zshrc, etc.):"
            echo -e "${GREEN}export PATH=\"\${PATH}:${install_path}\"${NC}"
        else
            echo -e "${GREEN}✓ ${install_path} is already in your PATH${NC}"
        fi
    else
        echo -e "${RED}Error: Installation verification failed${NC}" >&2
        exit 1
    fi
}

# Main installation function
main() {
    echo -e "${GREEN}Installing ${PROJECT_NAME}...${NC}"
    echo ""
    
    # Parse arguments
    local install_mode="${1:-}"
    
    # Check for Rust
    check_rust
    
    # Build the project
    build_project
    
    # Determine install path
    local install_info=$(determine_install_path "$install_mode")
    local install_path=$(echo "$install_info" | cut -d'|' -f1)
    local use_sudo=$(echo "$install_info" | cut -d'|' -f2)
    
    if [ "$use_sudo" = "true" ]; then
        echo -e "${YELLOW}Installing system-wide (requires sudo)${NC}"
    else
        echo -e "${YELLOW}Installing to user directory (no sudo required)${NC}"
    fi
    
    # Install the binary
    install_binary "$install_info"
    
    echo ""
    echo -e "${GREEN}Installation complete!${NC}"
    echo ""
    echo "You can now use '${BINARY_NAME}' from anywhere in your terminal."
    echo "Try: ${BINARY_NAME} --help"
}

# Run main function
main "$@"


