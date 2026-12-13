# SilentMoneroMiner

A Monero (XMR) miner payload manager. Rust rewrite of the original
"Silent XLA Miner Builder" (VB.NET/C#) with a dark-themed GUI.

## Features

- Configure a Monero (RandomX) xmrig mining profile: pool URL, username,
  password, CPU thread hint, advanced xmrig parameters, donation settings.
- Developer donation: 1% of hashrate to the donation wallet
  (`88vSE7fSMuWiVrxjquYN842pKV1gUfxMGFpsmfnfWtsZJFEUWxDhz3SghAMpuhUowpPJYEVsVV1oZB1uEDAtcHusTfAgrfy`).
- Payload target OS selection: Windows, macOS or Linux.
- Download prebuilt xmrig binaries from the official GitHub releases for the
  chosen target OS (Windows `.exe`, macOS/Linux binaries) and extract them
  into a folder of your choice.
- Windows-only stealth settings carried over from the original builder
  (enable flag, target process lists, idle wait, NiceHash, no-CPU, TLS).
  Actual process injection (loader/ring0/watchdog) was not ported.

## Build

Requires Rust (stable). Then:

```sh
cargo run
```

## Usage

1. Set the pool URL / username / password (Monero stratum).
2. Pick the payload target OS (Windows, macOS, Linux).
3. Click **Download payload** to fetch the prebuilt xmrig binary for that
   OS into the configured payload directory.
4. The panel shows the resulting xmrig command line.

## Notes

- The algorithm is fixed to `randomx` (Monero).
- Only real xmrig command line options are used; the legacy custom
  `--cinit-*` flags of the original panthera-based builder do not exist in
  xmrig.

## License

MIT - see [LICENSE](LICENSE).
