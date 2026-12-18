# HTML-first reactivity preview

This experimental example in a personal fork explores the Laravel Rust HTML response and typed query APIs as a basis for a Livewire-style adapter. It is not an official integration or a stateful framework.

- GET /rustwire-preview: full HTML page, works without JavaScript.
- GET /rustwire-preview/fragment?count=7: server-rendered form fragment.
- public/rustwire-preview.js: progressive enhancement with fallback navigation and keyboard focus restoration.

The count is untrusted, read-only URL input, clamped to a bounded range. It is not trusted server state, and neither endpoint changes application data. A production RustWire adapter would need authenticated component identity, session/tenant binding, CSRF protection for writes, action authorization, replay handling and a durable state strategy. This demo deliberately does not claim those capabilities.

Run the application using its normal development commands, then open /rustwire-preview. Run cargo test --test rustwire_preview for the route test.
