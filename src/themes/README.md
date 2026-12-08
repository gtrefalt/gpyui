# Vendored native theme

`macos-classic.json` is an unchanged copy of Longbridge GPUI Kit’s
[theme at revision 24bbe05a8345e463355792e6d070f2269aec2e7a](https://github.com/longbridge/gpui-kit/blob/24bbe05a8345e463355792e6d070f2269aec2e7a/themes/macos-classic.json).
License: MIT (see GPUI Kit’s notice in `src/gpyui/THIRD_PARTY_NOTICES.txt`).
SHA-256: `f36b9b670b7e329139bf3a5118acbc49b877e3bfe8df96fa36d3d4ac3112e966`.

Both Classic configs are compiled into Rust. Kit parses colors and highlights;
gpyui supplies Kit’s omitted scalar defaults so switching from a custom theme
cannot leak typography, radius or shadows. Explicit Python overrides then apply.
