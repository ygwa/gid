# SSH Integration

gid provides comprehensive SSH key management, including automatic SSH config updates and ssh-agent integration.

## Overview

When you configure an identity with an SSH key, gid can:
- Add host configurations to `~/.ssh/config`
- Automatically add keys to ssh-agent
- Generate new SSH key pairs
- Manage multiple SSH keys for different identities

## Configuration

### Adding Identity with SSH Key

```bash
# Add identity with existing SSH key
gid add -i work -n "John Doe" -e "john@company.com" --ssh-key ~/.ssh/id_work

# Or use short flags
gid add --id work --name "John Doe" --email john@company.com -s ~/.ssh/id_work
```

### SSH Config

gid manages your `~/.ssh/config` file by adding entries for each identity:

```ssh
# gid managed - work
Host github-com-work
    HostName github.com
    User git
    IdentityFile ~/.ssh/id_work
    IdentitiesOnly yes
```

The Host alias format is `{hostname}-{identity_id}` (e.g., `github-com-work`).

### Using SSH with Different Identities

When you switch to an identity with an SSH key configured:

1. gid adds the key to ssh-agent (if available)
2. gid updates `~/.ssh/config` with the host entry
3. You can then use the alias in your git remote URLs

**Example:**

```bash
# After switching to 'work' identity
# Edit your .git/config or use the alias directly
git remote add origin git@github-com-work:username/repo.git
```

## ssh-agent Integration

gid integrates with ssh-agent to manage your keys in memory.

### Automatic Key Loading

When you switch identities, gid automatically:
1. Checks if ssh-agent is running
2. Adds the identity's SSH key to the agent
3. Uses the key for authentication

### Manual ssh-agent Commands

While gid handles ssh-agent automatically, you can manage keys manually:

```bash
# List keys in agent
ssh-add -l

# Add a specific key
ssh-add ~/.ssh/id_work

# Remove a key
ssh-add -d ~/.ssh/id_work

# Clear all keys
ssh-add -D
```

## SSH Key Generation

gid can generate new SSH key pairs:

```bash
# Not implemented via CLI yet - use ssh-keygen directly
ssh-keygen -t ed25519 -C "john@company.com" -f ~/.ssh/id_work
```

### Recommended Key Types

- **Ed25519** (recommended) - Modern, fast, secure
- **RSA** (4096 bits) - Widely supported

## Security Considerations

### File Permissions

gid automatically sets correct permissions:
- `.ssh/` directory: `700`
- SSH config file: `600`
- Private keys: `600`

### Key Management

1. **Never commit SSH keys** to version control
2. **Use different keys** for different purposes (work vs personal)
3. **Protect private keys** with a passphrase
4. **Rotate keys periodically**

## Troubleshooting

### Key Not Found

```bash
# Verify key exists
ls -la ~/.ssh/id_work

# Check key format
ssh-keygen -l -f ~/.ssh/id_work
```

### ssh-agent Not Running

```bash
# Start ssh-agent
eval "$(ssh-agent -s)"

# Or on macOS (should start automatically)
ssh-add -K ~/.ssh/id_work
```

### Authentication Fails

1. Verify the key is added to your Git hosting provider
2. Check the public key is in `~/.ssh/id_work.pub`
3. Ensure SSH config Host matches your remote URL

## Configuration Reference

### Identity SSH Options

```toml
[[identities]]
id = "work"
name = "John Doe"
email = "john@company.com"
ssh_key = "~/.ssh/id_work"  # Path to private key
```

### Environment Variables

| Variable | Description |
|----------|-------------|
| `SSH_AUTH_SOCK` | ssh-agent socket (auto-detected) |
