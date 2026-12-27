# Code signing policy

Crystal Ball Video Converter distributes Windows installer packages built from
this public GitHub repository.

## Current status

The project is preparing an application to the SignPath Foundation open-source
code-signing program. No SignPath certificate or approval is currently claimed.
Until the project is accepted and signing is configured, release installers
may remain unsigned and Windows SmartScreen warnings may appear.

If accepted and enabled, the release pages will state:
"Free code signing provided by SignPath.io, certificate by SignPath Foundation".

## Project roles

- Authors/committers: the repository owner and maintainers with write access.
- Reviewers: the repository owner/maintainers. Contributions from people who
  are not committers must be reviewed before merging.
- Signing approvers: an explicitly authorized project maintainer. Every
  signing request requires manual approval; a successful build alone does not
  authorize signing.

The project will keep its GitHub and SignPath access protected with
multi-factor authentication.

## What we intend to sign

Only release artifacts built from the project's reviewed source code and
GitHub Actions workflow will be submitted for signing. Third-party components,
including the separately obtained FFmpeg binaries, remain the responsibility
of their respective publishers and will not be signed as if they were our own.

## Privacy

The application does not transfer personal information to other networked
systems unless specifically requested by the user or the person installing or
operating it. When the user manually checks for updates, the application
contacts the public GitHub Releases service to check for a newer version and,
if the user agrees, downloads the release installer.

Third-party components and services have their own privacy policies and terms.

## Verification and release source

Users should download installers only from the
[official GitHub Releases page](https://github.com/rvd-veen/CrystalBall-VideoConverter/releases).
Once signing is enabled, this policy will identify the signing provider and
explain how to verify the signature.

Signing credentials and API tokens must be stored as protected GitHub/SignPath
secrets and must never be committed to this repository.
