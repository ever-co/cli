# Ever CLI

`ever-cli` is the root router for the Ever CLI ecosystem.

It provides a single top-level command:

```bash
ever <product> <command> [args...]
```

Examples:

```bash
ever works init
ever works --help
ever install works
ever doctor
```

`ever 0` is the same as `ever zero`, `ever 1` as `ever one`, and `ever platform` as `ever co`. The names of every product's command and package are in the [registry](./docs/SPEC.md#sub-cli-registry).

The router does not contain product-specific business logic. It resolves and forwards commands to product CLIs such as `ever-works`.

## Current Architecture

This repository is being migrated from the old TypeScript stub to a Rust-based router with:

- a native Rust binary as the runtime
- a thin npm wrapper in `bin/ever.js`
- platform-specific npm packages for native binaries
- manifest-based plugin resolution via `~/.ever/plugins.json`

Reference docs:

- [docs/SPEC.md](./docs/SPEC.md)
- [docs/IMPLEMENTATION_SPEC.md](./docs/IMPLEMENTATION_SPEC.md)

## Local Development

Build the native router:

```bash
cargo build --release
```

Run the wrapper against the local build:

```bash
node ./bin/ever.js --help
```

Or after install:

```bash
ever --help
```

Useful commands:

```bash
npm run sync:versions
npm run check:publish-prereqs
```

## Packaging Model

The main package is:

- `ever-cli`

It depends on platform-specific native packages such as:

- `@ever-co/cli-linux-x64-gnu`
- `@ever-co/cli-darwin-arm64`
- `@ever-co/cli-win32-x64-msvc`

The publish flow is:

1. build native binaries
2. prepare platform package directories
3. publish platform packages
4. publish the main `ever-cli` package

The macOS and the glibc Linux binaries are built on Linux with Zig, and the Windows on ARM binary on x64 Windows with LLVM
MinGW (`.github/actions/setup-cross-build`). They run on macOS 11, glibc 2.28 (Debian 10, Ubuntu 20.04, RHEL 8) and
anything newer. The build machine cannot start all of them, so `scripts/ci/check-cross-binary.mjs` reads every binary and
checks the CPU, the libraries it needs, the oldest system it runs on, and the signature for macOS on arm64.

## Publishing on NPM

Publishing is currently driven by GitHub Actions:

- native build workflow:
  - `.github/workflows/build-native-binaries.yml`
- npm publish workflow:
  - `.github/workflows/publish-npm-packages.yml`

Before publish, the npm token must have publish access to the `@ever-co` npm scope.

The publish workflow now verifies:

- npm authentication via `npm whoami`
- scope access via `npm access list packages @ever-co --json`

If those checks fail, the workflow stops before building and publishing artifacts.

### Windows code signing

Both workflows Authenticode-sign `ever.exe` (x64 and arm64) right after `cargo build`, with Ever's Azure Artifact
Signing (formerly Trusted Signing) identity: account `ever`, certificate profile `ever-public-trust`, publisher
`Ever Co. LTD`. The step lives in `.github/actions/sign-windows-binary` and checks the result with
`Get-AuthenticodeSignature` (status `Valid`, signer `Ever Co. LTD`, timestamped).

- Secrets: `AZURE_TENANT_ID`, `AZURE_CLIENT_ID`, `AZURE_CLIENT_SECRET` (a service principal with the
  Artifact Signing Certificate Profile Signer role).
- Optional repository variables: `AZURE_CODE_SIGNING_ENDPOINT` (default `https://eus.codesigning.azure.net/`),
  `AZURE_CODE_SIGNING_ACCOUNT` (default `ever`), `AZURE_CERT_PROFILE_NAME` (default `ever-public-trust`).
- Without the secrets (forks, pull requests from forks) the build workflow leaves `ever.exe` unsigned with a
  warning. The publish workflow fails instead, so npm never gets an unsigned binary.

### Manual prerequisite check

```bash
npm run check:publish-prereqs
```

## CI

GitHub Actions is the primary CI path for native builds and npm publishing.

CircleCI is kept as an additional build verification path and no longer documents the old npm release flow.

## License

Ever® CLI is open source under the [Apache License, Version 2.0](LICENSE). Copyright © 2019-present, Ever Co. LTD (see [NOTICE](NOTICE)).

You may use, change and distribute it, in open-source and in closed-source products, under the terms of that license. Please see [LICENSE.md](LICENSE.md) for more information.

We support the open-source community. If you're building awesome non-profit/open-source projects, we're happy to help with a free hosting option (subject to [acceptance criteria](https://github.com/ever-co/gauzy/wiki/Free-license-and-hosting-for-Non-profit-and-Open-Source-projects)). Feel free to contact us at <mailto:ever@ever.co> to make a request.
