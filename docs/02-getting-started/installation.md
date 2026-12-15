# Installation

MathMark is a desktop application for macOS, Linux and Windows.

## Requirements

- macOS 14 or later (for the macOS build), or a supported Linux/Windows
  desktop.
- No network connection is required to run the app; MathMark works fully
  offline.

## Installing

1. Download the MathMark application for your platform.
2. On macOS, open the disk image and drag **MathMark** into `Applications`.
3. On the first launch, macOS may prompt for **Accessibility** permission.
   MathMark uses it to detect clicks on the Dock so it can behave like a
   native taskbar; the app does not read your screen content. Follow the
   onboarding prompt to grant access.

## Launching

Launch MathMark from your applications menu or the Finder/Explorer. A new
untitled document opens automatically.

## Where things are stored

- Your documents (`.calc.md` files) live wherever you save them.
- Application preferences (theme, fonts, sizes) are stored in the standard
  user preferences location and are applied the next time you open the app.

## Updating

Installing a newer build replaces the application. Your documents and
preferences are preserved because they live outside the application bundle.

## Uninstalling

Remove the application bundle. An uninstall helper is provided for users who
want to also clear preferences; see the project's `scripts` documentation for
details.
