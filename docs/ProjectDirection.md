Primary goal:
Achieve strong compatibility with legally obtained commercial original
Game Boy software.

Initial supported hardware:
Nintendo DMG Game Boy only.

Future compatibility boundary:
The architecture must permit future Game Boy Color support without requiring
replacement of the shared CPU engine, cartridge framework, frontend contract,
test infrastructure, or overall component scheduler.

Non-requirement:
No CGB behaviour will be implemented or claimed during the DMG phases.
Future-proofing must not introduce speculative abstractions that complicate
or weaken the DMG implementation.

Frontend:
A native Rust desktop application using a platform-independent emulator core.
No browser, WebView, React, or JavaScript runtime.
