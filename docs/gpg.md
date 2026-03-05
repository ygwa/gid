# GPG Signing

gid provides GPG key management for commit signing, ensuring your commits are verified and trusted.

## Overview

When you configure an identity with a GPG key:
- Commits are signed with your GPG key
- Signatures are visible on GitHub/GitLab
- Contributors can verify commit authenticity

## Configuration

### Adding Identity with GPG Key

```bash
# Add identity with GPG key
gid add -i work -n "John Doe" -e "john@company.com" --gpg-key ABCD1234

# With GPG signing enabled by default
gid add -i work -n "John Doe" -e "john@company.com" --gpg-key ABCD1234 --gpg-sign
```

### Enable GPG Signing for Existing Identity

Edit your config file:

```toml
[[identities]]
id = "work"
name = "John Doe"
email = "john@company.com"
gpg_key = "ABCD1234"
gpg_sign = true  # Enable automatic signing
```

Or use `gid doctor --fix` to enable it automatically.

## GPG Key Management

### List Available GPG Keys

```bash
# List secret keys
gpg --list-secret-keys --keyid-format long

# Or with full details
gpg --list-secret-keys
```

### Find Key by Email

```bash
# Search for key by email (not directly in gid, use gpg)
gpg --list-secret-keys --keyid-format long | grep -i "john@company.com"
```

### Verify Key Exists

gid automatically verifies your GPG key when you switch identities.

## Commit Signing

### Automatic Signing

When `gpg_sign = true` is set for an identity:

```bash
# Switch to identity with GPG signing
gid switch work

# All commits will now be signed
git commit -m "Signed commit"
```

### Manual Signing

You can also sign commits manually:

```bash
# Sign a single commit
git commit -S -m "Signed commit"

# Sign all commits in a range
git rebase -S HEAD~3 -i
```

### Verify Signed Commits

```bash
# Show commit signature
git log --show-signature

# Verify all commits
git verify-commit HEAD
```

### View Signatures in Git Log

```bash
# Show GPG signature status
git log --pretty=format:"%h %s %G?" 

# Detailed signature info
git log --show-signature
```

## GitHub/GitLab Integration

### Verified Commits on GitHub

When your commits are signed with a verified GPG key:
- GitHub shows "Verified" badge
- Your email must match your GitHub account

### Adding GPG Key to GitHub

1. Export your public key:
   ```bash
   gpg --armor --export ABCD1234
   ```

2. Copy the output (including `-----BEGIN PGP PUBLIC KEY BLOCK-----`)

3. Add to GitHub: Settings → SSH and GPG keys → New GPG key

## Security Considerations

### Key Security

1. **Protect your private key** with a strong passphrase
2. **Never share** your private key
3. **Backup** your keys securely
4. **Revoke** compromised keys immediately

### Best Practices

- Use a dedicated signing key separate from your encryption key
- Set an expiration date on your signing key
- Store master keys offline

## Troubleshooting

### No Key Found

```bash
# Check if GPG is installed
gpg --version

# List all secret keys
gpg --list-secret-keys
```

### Key Not in Agent

```bash
# Start gpg-agent
gpg-agent --daemon

# Or on macOS with GPG Suite
gpgconf --launch gpg-agent
```

### Signing Failed

Common causes:
1. GPG key not set in git config
2. Private key not available
3. Passphrase required but gpg-agent not running

```bash
# Check git config
git config --get user.signingkey

# Set signing key
git config --global user.signingkey ABCD1234

# Enable gpg-sign by default
git config --global commit.gpgsign true
```

### "no secret key" Error

```bash
# Export and re-import key
gpg --export-secret-keys ABCD1234 | gpg --import
```

## Configuration Reference

### Identity GPG Options

```toml
[[identities]]
id = "work"
name = "John Doe"
email = "john@company.com"
gpg_key = "ABCD1234"      # Key ID (from gpg --list-secret-keys)
gpg_sign = true          # Auto-sign commits
```

### Git Configuration

```bash
# Set default signing key
git config --global user.signingkey ABCD1234

# Auto-sign all commits
git config --global commit.gpgsign true

# Use specific GPG program
git config --global gpg.program gpg
```

## GPG Key Format

Key ID formats:
- **Short**: `ABCD1234` (8 characters)
- **Long**: `ABCDEF1234567890` (16 characters)
- **Fingerprint**: `ABC DEF12 CD34 5678 90AB CDEF 1234 5678 90AB CD` (spaces)

gid accepts both short and long formats.
