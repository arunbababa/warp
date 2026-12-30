# Warp Local on macOS

This fork makes the `warp-oss` entry point a local terminal. It uses a separate application identifier, opens a local workspace, disables persistent app credentials, and keeps Warp and Oz services offline. The shared HTTP transport returns a local unavailable response. Event streams are disabled. The app skips download attribution, the loopback HTTP server, URL overrides and remote subcommands. Only the terminal server worker is supported.

## Build and launch

Use a trusted checkout, the repository Rust toolchain, Xcode including the Metal toolchain, and protoc on PATH. Follow the upstream build prerequisites for your platform. Fetching build dependencies can require the network. From the root on a Mac with these prerequisites, run

```sh
script/macos/build-local-terminal
"script/macos/Warp Local.command"
```

Or open **Warp Local.command** in Finder after building. Keep the checkout in place. With dependencies already cached, set CARGO_NET_OFFLINE=true for Cargo. The build script selects a reduced feature set including tabs, shell completions, history and command corrections. It builds a development executable under target/debug. This is an unofficial build.

## Network boundary

The launcher requires the macOS sandbox-exec utility and the adjacent policy. It blocks outbound IP connections and IP binds for the terminal and its child processes, including loopback. This also restricts networked commands, SSH, package downloads, online coding assistants and local development servers. Use a separate approved terminal for those workflows. Running the binary directly omits the operating system policy.

The policy does not isolate the filesystem. The shell can load your normal startup files and history. External applications opened by the OS and other already-running services are outside the measured process tree. Do not use this as a general containment policy for untrusted code.

## Verification

Run `cargo test --locked -p warp_core --lib channel::state::tests`. For a runtime check, use a clean test account, verify the network deny rule with a control, and check the process tree on first launch and restart. Confirm a local shell starts and executes a command. Include both proxy-aware and direct connections in any network audit. Recheck before using a new revision.
