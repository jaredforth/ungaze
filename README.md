<p align="center"><img src="assets/logo.svg" width="96" alt="ungaze"></p>

# ungaze

A tiny Rust CLI that blocks adult websites on your machine. No dependencies, no daemon, no account.

It downloads the [StevenBlack porn-only hosts list](https://github.com/StevenBlack/hosts) and writes it into `/etc/hosts` inside a marked block, pointing every listed domain at `0.0.0.0`. Everything outside the block is left alone.

## Install

```sh
cargo install --git ssh://git@github.com/jaredforth/ungaze
```

## Use

```sh
sudo ungaze apply    # download the list and append it to /etc/hosts
sudo ungaze remove   # remove the block
ungaze status        # how many domains are blocked
```

Needs `curl` and write access to `/etc/hosts` (hence `sudo`). `apply` only appends a marked block and never rewrites your existing entries. `remove` strips that block (atomic write, one-time backup at `/etc/hosts.ungaze.bak`). To refresh the list, `remove` then `apply`. Flushes the DNS cache on macOS.

## Limits

- Anyone with sudo can run `remove`.
- Browsers using DNS-over-HTTPS bypass `/etc/hosts`; turn that off or use a DNS filter as well.
- Domain-level only: no per-URL or content filtering, and new sites appear only when you re-run `apply`.

## Name

After the "male gaze" (Laura Mulvey) and objectification theory: a way to stop being the one who looks.

## License

MIT
