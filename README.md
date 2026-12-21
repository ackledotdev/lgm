# Light(ning-fast) Git Manager

`lgm` is a simple command-line tool for managing your local Git repositories.
It primarily allows you to run batch commands on all your repositories simultaneously.

**This project is incomplete! Unimplemented features are ~~struck out~~ or otherwise marked.**

---

## Contributing

Submit an issue or pull request with any suggestions or improvements!

> "I can't read your code."

Sorry. First actual project in Rust here. Let me know what to do better.

---

## Installation and configuration

```bash
cargo install --git https://github.com/ackledotdev/lgm lgm
# later:
cargo install lgm   # Not published yet
# or
cargo binstall lgm  # Not published yet
```

### Building from source

```bash
git clone https://github.com/ackledotdev/lgm && cd lgm && cargo build --release && cargo install --path .
```

### Shell integration setup

**Note: The `init` command is implemented, but it relies on the `dir` command, which has not been implemented yet.**

Add the appropriate line to your shell's startup file (e.g. `~/.bashrc`, `~/.zshrc`, etc.):

Bash:
```bash
eval "$(lgm init bash [alias] [cd_command])" # Arguments are optional
# For example, using the alias `lcd` with zoxide's default prefix:
eval "$(lgm init bash lcd z)"
```

More shells perhaps to be supported in the future. Submit an issue!

### Environment variables

- `_LGMCD_NOECHO` - If set, disables echoing the underlying `cd` command.

## Usage

Basic examples:
```bash
lgm add [nickname] <path>  # Add a new repository. The nickname is
                           # calculated programatically if unset.
lgm ls                     # List all repositories.
lgm pull                   # (Not implemented yet) Pull all repositories.
lgm stat                   # (Not implemented yet) Run `git status` on all repositories.
```

With [shell integration](#shell-integration-setup):
```bash
$ pwd
/home/user
$ lgmcd lgm  # (Can be aliased)
cd -- /home/user/projects/lgm
$ pwd
/home/user/projects/lgm
```