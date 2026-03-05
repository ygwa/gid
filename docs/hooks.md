# Git Hooks

gid can install pre-commit hooks to automatically verify your identity before each commit, preventing accidental identity mismatches.

## Overview

The gid pre-commit hook:
- Runs `gid doctor` before each commit
- Blocks commits if identity is not configured
- Provides clear instructions for fixing issues
- Can be bypassed when needed

## Installation

### Local Hook (Recommended)

Install to the current repository:

```bash
gid hook install
```

This creates `.git/hooks/pre-commit` in your repository.

### Global Hook

Install globally for all repositories:

```bash
gid hook install -g
```

This uses Git's `core.hooksPath` configuration.

## How It Works

### Pre-commit Check Flow

```
git commit → pre-commit hook runs → gid doctor → 
  ├── Success → Commit allowed
  └── Failed → Commit blocked
```

### Hook Behavior

When you try to commit with a misconfigured identity:

```bash
$ git commit -m "My commit"

╭─────────────────────────────────────────────────╮
│  ⚠️  Git Identity Check Failed                  │
╰─────────────────────────────────────────────────╯

Error: Current identity does not match any configured identities

To fix: gid doctor --fix
To skip: GID_SKIP=1 git commit
Or:      git commit --no-verify
```

## Bypassing the Hook

### Temporary Bypass

```bash
# Using environment variable
GID_SKIP=1 git commit -m "Commit message"

# Using git option
git commit --no-verify -m "Commit message"
```

### Permanent Disable (Not Recommended)

Remove the hook:
```bash
gid hook uninstall
```

## Checking Hook Status

```bash
# Check if hook is installed
gid hook status
```

Output examples:

```
# Local hook installed
✓ Local hook installed at: /path/to/repo/.git/hooks/pre-commit

# Global hook installed  
✓ Global hook installed via core.hooksPath

# Not installed
✗ No hook installed
```

## Configuration

### Settings Options

```toml
[settings]
# Enable/disable pre-commit check (for future use)
pre_commit_check = true

# Strict mode - block commits even for warnings
strict_mode = false
```

### Per-Repository Settings

You can create a `.gid` file in each repository:

```
# Use 'work' identity for this repo
work
```

Or in TOML format:

```toml
# .gid
identity = "work"

# Optional: auto-switch when entering directory
auto_switch = true
```

## Hook Content

The installed hook is a shell script that:

1. **Checks for bypass** - Skips if `GID_SKIP=1`
2. **Verifies gid available** - Warns if not found
3. **Runs doctor** - Executes `gid doctor`
4. **Blocks on failure** - Exits with error if issues found
5. **Shows fix instructions** - Provides clear guidance

### Hook Script Location

- **Local**: `.git/hooks/pre-commit`
- **Global**: Configured via `git config core.hooksPath`

## Troubleshooting

### Hook Not Running

```bash
# Check if hook exists
ls -la .git/hooks/pre-commit

# Check hook permissions
ls -la .git/hooks/
```

### "gid not found" Warning

The hook requires `gid` to be in your PATH. Options:

1. Install gid globally:
   ```bash
   cargo install --path .
   ```

2. Or use full path in hook (edit manually)

### Hook Blocks Legitimate Commits

1. Check your configuration:
   ```bash
   gid doctor
   ```

2. Fix issues:
   ```bash
   gid doctor --fix
   ```

3. Or bypass temporarily:
   ```bash
   git commit --no-verify -m "message"
   ```

## Advanced Usage

### Multiple Identities

With multiple identities configured, the hook checks:
1. Current git config (user.name, user.email)
2. Matches against configured identities
3. Warns if identity is unknown

### Strict Mode

Enable strict mode to block even warnings:

```toml
[settings]
strict_mode = true
```

### Custom Hooks

You can add custom checks after the gid hook:

```bash
# In .git/hooks/pre-commit after gid check
# Add your custom validation
npm test
# or other checks
```

## Uninstalling

```bash
# Uninstall local hook
gid hook uninstall

# Uninstall global hook
gid hook uninstall -g
```

## Security Considerations

1. **Review the hook** - Always check what the hook does
2. **No sensitive data** - Hook only runs gid doctor
3. **Audit trail** - Failed commits are logged in git history
4. **Bypass carefully** - Only use when necessary

## Configuration Reference

### Hook Commands

| Command | Description |
|---------|-------------|
| `gid hook install` | Install local hook |
| `gid hook install -g` | Install global hook |
| `gid hook uninstall` | Remove local hook |
| `gid hook uninstall -g` | Remove global hook |
| `gid hook status` | Show hook status |

### Environment Variables

| Variable | Description |
|----------|-------------|
| `GID_SKIP=1` | Bypass hook check |
| `GID_CONFIG_DIR` | Custom config path |

### Git Options

| Option | Description |
|--------|-------------|
| `git commit --no-verify` | Bypass all hooks |
