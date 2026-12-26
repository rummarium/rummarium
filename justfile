# Show available tasks
default:
    @just --list

# One-time setup after cloning: install git hooks (needs `cog`: cargo install cocogitto --locked)
setup:
    @command -v cog >/dev/null || { echo "cog not found: cargo install cocogitto --locked"; exit 1; }
    cog install-hook --all --overwrite
