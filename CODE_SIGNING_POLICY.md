# Code signing policy

Crystal Ball Video Converter distributes Windows installer packages built from
this public GitHub repository.

## Current status

The project is preparing an application to the SignPath Foundation open-source
code-signing program. No SignPath certificate or approval is currently claimed.
Until the project is accepted and signing is configured, release installers
may remain unsigned and Windows SmartScreen warnings may appear.

## What we intend to sign

Only release artifacts built from the project's reviewed source code and
GitHub Actions workflow will be submitted for signing. Third-party components,
including the separately obtained FFmpeg binaries, remain the responsibility
of their respective publishers and will not be signed as if they were our own.

## Release approval

Every release signing request must be reviewed and manually approved by an
authorized project approver. Signing credentials and API tokens must be stored
as protected GitHub/SignPath secrets and must never be committed to this
repository.

## Verification

Users should download installers only from the
[official GitHub Releases page](https://github.com/rvd-veen/CrystalBall-VideoConverter/releases).
Once signing is enabled, this policy will identify the signing provider and
explain how to verify the signature.

## Team security

People with write access to the repository and SignPath must enable
multi-factor authentication. Changes from non-committers must be reviewed
before being merged. Signing approvers must be trusted project maintainers.
