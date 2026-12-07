# Security Policy

## Supported versions

Security fixes are released for the latest minor version (currently **0.2.x**).

## Reporting a vulnerability

Please report privately using GitHub's **“Report a vulnerability”** (Security → Advisories) on this repository, or email **cumulus13@gmail.com** with the subject `memory-monitor security`.

Include: affected version and OS, a description, reproduction steps or a proof of concept, and the impact you see. Please do not open a public issue or discuss the problem publicly until a fix is available.

You can expect an acknowledgement within a few days and a status update as the fix progresses. Reporters are credited in the release notes unless they prefer to stay anonymous.

## Scope

In scope: the web dashboard and API (authentication, sessions, CSRF, injection, information disclosure), config handling, privilege-related behaviour of the cleanup engine, and release artifacts.

Out of scope: issues that require an attacker who already has administrator/root access to the host, findings that rely on exposing the plain-HTTP dashboard to untrusted networks without a TLS proxy (documented in [docs/security.md](docs/security.md)), and denial of service by a user who is already authenticated.

## Hardening

See [docs/security.md](docs/security.md) for the built-in protections, known limitations and a deployment checklist.

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)