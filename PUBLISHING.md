# Publishing to crates.io

This guide will walk you through publishing `read-vk6` to crates.io.

## Prerequisites

1. **Create a crates.io account**
   - Go to https://crates.io/
   - Sign in with your GitHub account

2. **Get your API token**
   - Visit https://crates.io/me
   - Click "New Token" and give it a name (e.g., "read-vk6-publishing")
   - Copy the token - you'll need it in the next step

3. **Login to crates.io from the command line**
   ```bash
   cargo login
   # Paste your API token when prompted
   ```

## Pre-publication Checklist

Before publishing, update the following fields in `Cargo.toml`:

- [ ] `authors` - Replace with your name and email
- [ ] `repository` - Replace with your actual GitHub repository URL
- [ ] Verify all dependencies are from crates.io (no git dependencies or path dependencies)
- [ ] Ensure `version = "0.1.0"` is correct for your initial release

## Publishing Steps

### 1. Update Cargo.toml

Edit `Cargo.toml` and replace these placeholder values:

```toml
authors = ["Your Name <your.email@example.com>"]
repository = "https://github.com/yourusername/read-vk6"
```

### 2. Verify the package builds

```bash
cargo build --release
cargo test
```

### 3. Check the package

This command simulates packaging without uploading:

```bash
cargo package --allow-dirty
```

Review the output to ensure all necessary files are included. Check `target/package/read-vk6-0.1.0/` to see what will be published.

### 4. Dry run the publish

```bash
cargo publish --dry-run
```

This verifies everything is ready without actually publishing.

### 5. Publish to crates.io

When you're ready:

```bash
cargo publish
```

🎉 Your crate is now published!

## Post-Publication

### Verify the publication

1. Visit https://crates.io/crates/read-vk6
2. Check that the README renders correctly
3. Verify the documentation builds at https://docs.rs/read-vk6

### Using your published crate

In other projects, add to `Cargo.toml`:

```toml
[dependencies]
read-vk6 = "0.1.0"
```

Then use it:

```rust
use read_vk6::read_vk6;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let surface = read_vk6(Path::new("sample.vk6"), true)?;
    println!("Height map shape: {:?}", surface.height.dim());
    Ok(())
}
```

## Publishing Updates

When you want to publish a new version:

1. Update the version in `Cargo.toml` following [Semantic Versioning](https://semver.org/):
   - **Patch** (0.1.1): Bug fixes
   - **Minor** (0.2.0): New features, backward compatible
   - **Major** (1.0.0): Breaking changes

2. Update `CHANGELOG.md` (create one if it doesn't exist)

3. Commit your changes:
   ```bash
   git add Cargo.toml CHANGELOG.md
   git commit -m "Bump version to 0.1.1"
   git tag v0.1.1
   git push origin main --tags
   ```

4. Publish:
   ```bash
   cargo publish
   ```

## Troubleshooting

### "not all crates are uploaded" error

Make sure all dependencies are available on crates.io. You cannot publish crates with git or path dependencies.

### Documentation fails to build

- Test locally: `cargo doc --no-deps --open`
- Check for missing documentation in public API items
- Ensure all dependencies support docs.rs

### Package too large

crates.io has a 10MB limit. Use `.gitignore` patterns in `Cargo.toml`:

```toml
[package]
exclude = [
    "tests/data/*.vk6",
    "tests/out/*",
]
```

## Additional Resources

- [The Cargo Book - Publishing on crates.io](https://doc.rust-lang.org/cargo/reference/publishing.html)
- [crates.io Policies](https://crates.io/policies)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
