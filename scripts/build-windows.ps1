#!/usr/bin/env pwsh
# Copyright (c) 2026, Miguel A. Baldi Hörlle <miguel@baldi.dev>. All rights reserved. Use of
# this source code is governed by the GPL-3.0 license that can be
# found in the COPYING file.

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# PS 7.3+: make native commands throw on non-zero exit (bash `set -e` behavior).
if (Get-Variable PSNativeCommandUseErrorActionPreference -ErrorAction SilentlyContinue) {
    $PSNativeCommandUseErrorActionPreference = $true
}

# Deprecated for now.
# We should later use it for portable version of Halloy.

$ExeName      = 'krust.exe'
$Target       = 'x86_64-pc-windows-msvc'
$CargoProfile = 'packaging'          # renamed: $Profile is an automatic variable

# Read VERSION once and trim the trailing newline (handles CRLF on Windows).
$versionRaw = (Get-Content -Path 'VERSION' -Raw).Trim()

# `grep -q '\..*\.' VERSION` — at least two dots ⇒ use as-is, else append `.0`.
$KrustVersion =
    if ($versionRaw -match '\..*\.') { $versionRaw }
    else                             { "$versionRaw.0" }

# Update package version on Cargo.toml
if (-not (Get-Command cargo-set-version -ErrorAction SilentlyContinue)) {
    cargo install cargo-edit
    if ($LASTEXITCODE -ne 0) { throw "cargo install cargo-edit failed (exit $LASTEXITCODE)" }
}

cargo set-version $KrustVersion
if ($LASTEXITCODE -ne 0) { throw "cargo set-version failed (exit $LASTEXITCODE)" }

# Build binary
rustup target add $Target
if ($LASTEXITCODE -ne 0) { throw "rustup target add failed (exit $LASTEXITCODE)" }

cargo build --profile $CargoProfile --locked --target=$Target
if ($LASTEXITCODE -ne 0) { throw "cargo build failed (exit $LASTEXITCODE)" }

# Ensure destination directory exists (cargo usually creates it, but be safe).
$destDir = "target/$CargoProfile"
if (-not (Test-Path -LiteralPath $destDir)) {
    New-Item -ItemType Directory -Path $destDir -Force | Out-Null
}

# Copy the built binary into target/<profile> (bash `cp -fp`).
Copy-Item -LiteralPath "target/$Target/$CargoProfile/$ExeName" -Destination $destDir -Force
