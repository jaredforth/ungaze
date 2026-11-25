<p align="center"><img src="assets/logo.svg" width="96" alt="ungaze"></p>

# ungaze

A tiny Rust CLI that blocks adult websites on your machine. No dependencies, no daemon, no account.

It downloads several public adult-site blocklists ([StevenBlack](https://github.com/StevenBlack/hosts), [Sinfonietta](https://github.com/Sinfonietta/hostfiles), [OISD NSFW](https://oisd.nl)), merges and de-duplicates them (~550k domains), and writes them into the hosts file inside a marked block, pointing every domain at `0.0.0.0`. Everything outside the block is left alone.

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

Works on macOS, Linux and Windows (hosts file: `/etc/hosts` or `C:\Windows\System32\drivers\etc\hosts`). Needs `curl` (built into Windows 10+) and root / an administrator shell (`sudo ungaze ...` on macOS and Linux). `apply` only appends a marked block and never rewrites your existing entries. `remove` strips that block (atomic write, one-time backup at `<hosts>.ungaze.bak`). To refresh the list, `remove` then `apply`. Flushes the OS DNS cache (best effort).

## Limits

- Anyone with sudo can run `remove`.
- Browsers using DNS-over-HTTPS bypass `/etc/hosts`; turn that off or use a DNS filter as well.
- Domain-level only: no per-URL or content filtering, and new sites appear only when you re-run `apply`.

## Name

After the "male gaze" (Laura Mulvey) and objectification theory: a way to stop being the one who looks.

## License

MIT
