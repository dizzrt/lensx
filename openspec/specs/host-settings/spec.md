# Host Settings Specification

## Purpose

Define the accepted Host-owned settings page, its initial preferences and
plugins sections, supported theme and locale values, and the Rust/Tauri
persistence boundary for application preferences.

## Requirements

### Requirement: Settings must be provided as a Host-owned capability

Settings MUST remain a Host-owned page in the existing main-window shared content region. Its active state MUST use the common non-searchable page context, accessible close control, and decorative avatar.

#### Scenario: Open the settings page

- **WHEN** the `lensx.core.open_settings` Action successfully opens settings
- **THEN** the shared content region of the existing main window displays the
  Host settings page
- **THEN** the active page identity has `owner_id` equal to `lensx.core`
- **THEN** the active page identity has `page_id` equal to `settings`
- **THEN** the top context bar displays the localized Host owner name and the
  Action name that opened settings
- **THEN** the context bar displays an accessible close icon button and the
  avatar remains a non-interactive placeholder
- **THEN** the main window uses the fixed `page` presentation height so the
  page-context bar and settings content region are both visible
- **THEN** the application has not created a second Tauri window

#### Scenario: Switch locale while settings is open

- **WHEN** the settings page is active and the user successfully switches the
  application locale
- **THEN** the owner name and Action name in the context bar update to the new
  locale
- **THEN** the context does not depend on stale display strings copied when the
  page opened

#### Scenario: Close settings

- **WHEN** the user activates the context bar's close icon button
- **THEN** the App Shell closes settings and returns to the home presentation
  state
- **THEN** keyboard focus returns to the launcher input
- **THEN** the avatar placeholder receives no focus and triggers no action

#### Scenario: Inspect settings runtime ownership

- **WHEN** the Host registers the settings Action and settings page
- **THEN** settings does not depend on a plugin manifest, plugin lifecycle, or
  plugin runtime
- **THEN** the settings page provider and execution entry point remain inside
  the trusted Host boundary

#### Scenario: Open the Host settings page in the existing window
- **WHEN** the Host opens or renders settings within the existing main-window content region
- **THEN** The application MUST implement settings as a Host page with owner
  `lensx.core` and page ID `settings`. Settings MUST render in the shared content
  region of the existing Tauri main window. It MUST NOT create a separate Tauri
  settings window and MUST NOT register, label, or execute settings as a plugin.

#### Scenario: Replace the Launcher input with settings page context
- **WHEN** the settings page is active in the shared App Shell
- **THEN** While settings is active, the App Shell MUST replace the launcher input in the
  unified top slot with a non-searchable page-context bar. In the current locale,
  the context bar MUST display the Host owner name and the name of the Action that
  opened the page, and MUST provide an accessible close icon button. It MUST NOT
  display the former standalone settings title, opening-source description, or
  text Close button. The avatar placeholder on the right MUST remain visible and
  non-interactive. The existing preferences and plugins content and the
  PageErrorBoundary MUST remain in the shared content region.

### Requirement: The first settings version must contain preferences and plugins sections

Settings MUST provide accessible Preferences, Plugins, and Shortcuts navigation on the left, defaulting to Preferences. Preferences MUST retain localized single-select controls; Plugins and Shortcuts MUST display only current Host-confirmed facts, status, and operations.

#### Scenario: View the default Preferences section

- **WHEN** the user opens the settings page
- **THEN** the left navigation exposes Preferences as the current selection
- **THEN** the right pane displays the color-theme and language settings
- **THEN** every setting and control has a localized label and accessible name
- **THEN** each setting displays one current selection and reveals the other
  candidates only when its select is expanded

#### Scenario: View language choices in either interface locale

- **WHEN** the user expands the language select in the `en-US` or `zh-CN`
  interface
- **THEN** the `en-US` option is displayed as `English`
- **THEN** the `zh-CN` option is displayed as `简体中文`

#### Scenario: Read the preference descriptions

- **WHEN** the user reads the color-theme and language descriptions in the
  `en-US` or `zh-CN` interface
- **THEN** the color-theme description explains only that it selects the lensX
  appearance and the language description explains only which language lensX
  uses
- **THEN** neither description mentions the Host, Semi Design, a component
  library, or another internal implementation detail

#### Scenario: Switch top-level sections with the keyboard

- **WHEN** the user selects Plugins from Preferences with the keyboard
- **THEN** the left navigation exposes Plugins as the current selection and
  retains visible focus
- **THEN** the right pane displays the current Plugin Management content
  without creating another Host page or window

#### Scenario: View the plugins section without registrations

- **WHEN** the user enters the `Plugins` section and the current available
  Registration snapshot is empty
- **THEN** the page displays a localized empty state and the trusted local
  installation entry point
- **THEN** the page does not fabricate plugin content or present Manager
  degradation as an ordinary empty state

#### Scenario: View the plugins section with registrations

- **WHEN** the user enters the `Plugins` section and the current available
  Registration snapshot contains entries
- **THEN** the page displays the current plugin list and permits selection of a
  revision-consistent Host-owned detail
- **THEN** lifecycle, replacement and data controls remain inside the trusted
  Host settings boundary and no marketplace operation is displayed

#### Scenario: Switch locale while settings is open

- **WHEN** the user successfully switches the application locale
- **THEN** the left navigation, right-pane section heading, and current
  settings content update together to the new locale
- **THEN** the current section and keyboard-focus semantics remain stable

#### Scenario: Choose a top-level settings section
- **WHEN** settings opens or the user navigates among Preferences, Plugins, and Shortcuts
- **THEN** settings MUST provide localized accessible `Preferences`, `Plugins`, and `Shortcuts` top-level navigation on the left
- **THEN** opening settings MUST select `Preferences` by default, with only the current section in the right pane
- **THEN** navigation MUST expose localized accessible names, current selection, visible focus, and keyboard and pointer selection

#### Scenario: Present theme and language preference choices
- **WHEN** the Preferences section displays its selectable settings
- **THEN** `Preferences` MUST contain color-theme and language settings. Each setting
  MUST use an accessible single-select control instead of displaying every
  option persistently side by side. User-visible descriptions MUST explain only
  the observable purpose of each setting and MUST NOT expose the Host, a
  component library, or another internal implementation detail. In every
  interface locale, the language select MUST display `en-US` as `English` and
  `zh-CN` as `简体中文`; language names MUST NOT be translated according to the
  current interface locale.

#### Scenario: Render the Plugins section from trusted Registration state
- **WHEN** the Plugins section is active
- **THEN** `Plugins` MUST provide the Host-owned local plugin management capability from
  the `plugin-management-settings` specification and MUST render only current
  Registration facts and operations exposed by trusted typed services. It MUST
  NOT display fabricated plugin data, expose plugin management to plugin code,
  or provide marketplace and remote-distribution operations.

#### Scenario: Enter Shortcuts using the keyboard
- **WHEN** the user selects Shortcuts with the keyboard
- **THEN** navigation selection and right-pane content update together while focus remains visible
- **THEN** the same Host settings Page displays one Launcher row and editable Action rows without creating a new window
- **THEN** long lists scroll within the right pane while the shared header and left navigation remain in place

### Requirement: Settings must separate the shared header, navigation, and content with themed boundaries

Settings MUST separate shared header, left navigation, and right content with themed boundaries. The fixed 650×600 layout MUST scroll its content independently without resizing the window or changing other pages.

#### Scenario: Open settings

- **WHEN** `lensx.core/settings` becomes active in the fixed Host page surface
- **THEN** a complete horizontal boundary separates the shared header from the
  settings content
- **THEN** a continuous vertical boundary separates the left navigation from
  the right pane
- **THEN** the right pane displays Preferences by default while the native
  window retains the `650×600` Host page presentation

#### Scenario: Show long content in the fixed viewport

- **WHEN** the current settings section exceeds the height available to the
  right pane
- **THEN** the right pane can scroll independently and remains readable
- **THEN** the shared header, left navigation, horizontal boundary, and vertical
  boundary remain stable

#### Scenario: Switch between light and dark themes

- **WHEN** the application switches between light and dark themes while
  settings is visible
- **THEN** the horizontal boundary, vertical boundary, navigation selection,
  and focus state use the corresponding theme tokens
- **THEN** the boundaries and interaction states do not communicate meaning by
  color alone

#### Scenario: Open another page

- **WHEN** the App Shell displays Home, Search, another Host page, or a Plugin
  page
- **THEN** the settings-specific split-layout modifier is not applied
- **THEN** those surfaces retain their existing layout and presentation
  semantics

#### Scenario: Render settings boundaries under the shared header
- **WHEN** the Host settings page is active
- **THEN** When the `lensx.core/settings` Host page is active, the App Shell MUST display
  a horizontal boundary across the content width between the shared page-context
  header and the settings content. Settings MUST use a left top-level navigation
  and a right current-section pane, separated by a vertical boundary that extends
  from below the header to the bottom of the content. The boundaries MUST use
  supported application theme tokens, remain distinguishable in light and dark
  themes, and MUST NOT present the header, navigation, or content as separate
  persistent cards.

#### Scenario: Scroll long settings content within the fixed viewport
- **WHEN** settings content is laid out or scrolled within the available height
- **THEN** The layout MUST retain the fixed `650×600` Host page presentation. The right
  pane MUST scroll independently within its available height, and long content
  MUST NOT enlarge the native window, cover the shared header, or move the left
  navigation outside the available area. The settings-specific layout MUST NOT
  change Home, Search, another Host page, or a Plugin page.

### Requirement: Preferences must use supported theme and locale values

The color-theme setting MUST accept only `light` or `dark`, and the language
setting MUST accept only `en-US` or `zh-CN`. The preferences page MUST reuse
the root theme and localization providers and MUST NOT create page-private
global sources for theme or locale.

#### Scenario: Switch the color theme

- **WHEN** the user selects a supported color theme different from the current
  value in settings
- **THEN** the application requests persistence of a complete preference
  snapshot containing the new theme
- **THEN** the root theme provider switches to the selected theme after
  persistence succeeds
- **THEN** the settings page, App Shell, and Semi Design content use the same
  theme

#### Scenario: Switch the application locale

- **WHEN** the user selects a supported locale different from the current
  value in settings
- **THEN** the application requests persistence of a complete preference
  snapshot containing the new locale
- **THEN** the root localization provider, Semi Design locale, and document
  language switch together after persistence succeeds
- **THEN** the settings page and page-context header use product copy in the
  new locale

#### Scenario: Submit an unsupported preference value

- **WHEN** the frontend or persistence boundary receives a theme or locale
  value outside the supported enumerations
- **THEN** the system rejects the value and returns a diagnosable error
- **THEN** the root providers retain the last successfully confirmed values

### Requirement: Application preferences must persist through a Rust/Tauri boundary

Rust MUST own a serializable `AppPreferences` value containing `theme_mode`
and `locale`. The application MUST read and write complete preferences through
typed Tauri commands. If the preferences file is missing, the application MUST
use `light` and `en-US` defaults. Reads and writes MUST validate enumeration
values, and writes MUST avoid leaving a partial file.

#### Scenario: First launch without a preferences file

- **WHEN** the application cannot find a preferences file during startup
- **THEN** Rust returns `theme_mode = light` and `locale = en-US`
- **THEN** AppProviders completes the initial product render with those defaults

#### Scenario: Restore saved preferences during startup

- **WHEN** the application reads valid saved preferences during startup
- **THEN** AppProviders uses the saved theme and locale for the initial product
  App render
- **THEN** the user does not need to reselect the last preferences confirmed as
  saved

#### Scenario: Save preferences successfully

- **WHEN** Rust receives a valid complete preference snapshot and completes an
  atomic write successfully
- **THEN** the command returns the preferences confirmed as saved
- **THEN** subsequent reads return the same theme and locale

#### Scenario: Reading preferences during startup fails

- **WHEN** the preferences file is unreadable, malformed, or contains an
  invalid enumeration value
- **THEN** Rust returns a serializable error with a stable code and safe message
- **THEN** the frontend continues startup with the default theme and locale
- **THEN** the frontend retains the error for localized, diagnosable feedback

#### Scenario: Saving preferences fails

- **WHEN** Rust cannot validate or atomically write new preferences
- **THEN** Rust returns a serializable error with a stable code and safe message
- **THEN** the frontend does not update the root providers
- **THEN** the settings controls retain or restore the last values confirmed as
  saved
- **THEN** the page displays localized failure feedback and does not claim that
  saving succeeded

### Requirement: The Host settings context must use lensX Owner presentation

Settings context MUST identify lensX as the Host Owner with its controlled icon and opening Action title. It MUST reuse shared context semantics and never substitute plugin presentation or the gear Action icon for Owner identity.

#### Scenario: Open Host settings from its Action

- **WHEN** the `lensx.core.open_settings` Action successfully opens
  `lensx.core/settings`
- **THEN** the Owner segment displays the lensX Host name and lensX Owner icon
- **THEN** the Action segment displays the opening settings Action name in the
  current locale
- **THEN** the close icon button is adjacent to the Action and has a localized
  accessible name for returning to Home
- **THEN** the settings page remains in the shared content region of the
  existing main window

#### Scenario: Switch locale while viewing segmented settings context

- **WHEN** the user successfully switches between English and Simplified
  Chinese while settings is open
- **THEN** the lensX Owner name, opening settings Action name, and close-button
  accessible name switch to the current locale
- **THEN** the lensX Owner icon and segmented structure remain stable
- **THEN** the page context does not depend on stale display strings copied
  when the page opened

#### Scenario: Inspect Host ownership of settings context

- **WHEN** a user or assistive technology inspects the Owner segment of the
  settings page
- **THEN** settings is presented as a page owned by the lensX Host rather than
  a plugin page
- **THEN** the Owner segment exposes no plugin navigation, management, or menu
  interaction
- **THEN** the settings-gear Action icon is not presented as the lensX Owner
  icon

#### Scenario: Resolve lensX Owner presentation for settings
- **WHEN** the shared page context resolves the active Host settings page
- **THEN** When the Host settings page is active, the page-context Owner segment MUST
  display the lensX Host name for the current locale and the Host-controlled
  lensX Owner icon. The Action segment MUST display the name of the Action that
  opened settings, and the close icon button MUST be adjacent to the Action. The
  system MUST present lensX as the Host Owner of the settings page and MUST NOT
  represent settings as a plugin or depend on plugin Manifest presentation data.

#### Scenario: Apply shared context behavior to the settings capsule
- **WHEN** the settings Owner and Action segments render or receive presentation updates
- **THEN** The settings page context MUST reuse the shared segmented page context's Owner
  icon fallback, theme, localization, text-constraint, accessibility, and window-
  dragging rules. The settings-gear Action icon MUST NOT replace the lensX Owner
  icon.

### Requirement: Shortcut settings MUST expose confirmed bindings and accessible editing

Shortcut settings MUST provide accessible recording, editing, optional-binding clearing, and restore-default operations, distinguishing configuration, runtime availability, and failure feedback. All copy, key displays, conflict targets, and statuses MUST support English and Simplified Chinese and the current theme. Operations MUST follow the binding, protection, uniqueness, and recovery contracts of `launcher-shortcuts`.

#### Scenario: Manage launcher and Action bindings
- **WHEN** the user views the Shortcuts section
- **THEN** the content groups use peer-level localized System shortcuts and Feature shortcuts headings, while the sidebar remains Shortcuts
- **THEN** the surface omits introductory, recording, unsaved-edit, and double-tap setup explanations; editing retains save/cancel controls and relevant operational feedback without empty feedback spacing
- **THEN** exactly one Launcher row shows its localized title, a type select with chord and modifier-double-tap choices, and the current shortcut; there is no separate Launcher double-tap row or Launcher delete control
- **THEN** each Action row shows type select, current shortcut, Action select, and a delete button in that order; each Action has at most one binding
- **THEN** Feature rows use spacing without inter-row dividers, while their enclosing group keeps its bottom divider
- **THEN** the Feature target dropdown excludes `lensx.core.hide_launcher` and `lensx.core.open_settings` by stable ID in all locales, including fallback options for existing rows; their ordinary Launcher search and Registry behavior is unchanged
- **THEN** existing bindings are not silently deleted and remain identifiable for explicit reassignment or deletion without reintroducing excluded targets into the dropdown
- **THEN** a compact localized empty state and Add button remain available below an empty list, without fabricated saved bindings
- **THEN** Restore default shortcuts is right-aligned at the end of System shortcuts before its bottom divider, and Add feature shortcut is right-aligned at the end of Feature shortcuts before its bottom divider
- **THEN** Restore requires confirmation and preserves the existing transaction boundary while changing only the System Launcher trigger, never deleting or rewriting Feature bindings

#### Scenario: Record a chord or choose a double tap
- **WHEN** the user starts editing a binding with keyboard or pointer
- **THEN** chord controls expose accessible recording status, live pressed-key feedback, a validated candidate, and cancellation; double-tap key cells are direct dropdowns offering only Cmd, Ctrl, Option, and Shift without a recording entry or lease
- **THEN** recording only collects candidates, without executing launcher or Action targets or consuming reserved system commands
- **THEN** Escape or cancellation discards the candidate and returns focus to the editing entry without changing confirmed bindings

#### Scenario: Show saving and conflict feedback
- **WHEN** the user saves candidate configuration
- **THEN** controls show progress, prevent duplicate submission of the same edit, and wait for Host confirmation
- **THEN** reserved combinations, duplicate bindings, stale configuration, and registration failures receive corresponding localized feedback; duplicates identify the occupying target
- **THEN** uncommitted candidates are not shown as active and failure preserves candidate input for correction

#### Scenario: Show double-tap authorization and target availability
- **WHEN** a saved double tap lacks input-monitoring authorization, monitoring fails, or an Action target is unavailable
- **THEN** the UI clearly distinguishes saved configuration from inactive entry points and displays safe status reasons
- **THEN** double-tap authorization is user-initiated only, and the selected Launcher entry shows its actual availability without claiming a hidden recovery chord exists
- **THEN** unavailable Action bindings remain viewable, editable, and clearable instead of disappearing from configuration

#### Scenario: Restore default configuration
- **WHEN** the user explicitly chooses and confirms restoring shortcut defaults
- **THEN** the full validation and save flow restores only the single Ctrl+Shift+Space Launcher chord and preserves all Action bindings from the latest confirmed snapshot
- **THEN** if that default chord is occupied by a Feature binding, restoration is rejected with a visible conflict and no Feature binding is cleared, replaced, or reassigned
- **THEN** save and conflict errors remain visible in the confirmation dialog; configuration changes received while it is open are not overwritten by an older snapshot
- **THEN** success displays the confirmed snapshot; failure follows shortcut compensation and degradation feedback without claiming restoration succeeded
- **THEN** theme, locale, plugin settings, and Recent/Pinned collections remain unchanged

#### Scenario: Change locale or theme while reading errors
- **WHEN** the user changes locale or theme while Shortcuts is editing, has a save failure, lacks authorization, or has an unavailable target
- **THEN** navigation, control labels, status, errors, and accessible names update consistently while preserving the candidate, selection, and reasonable focus
- **THEN** status is not conveyed by color alone and feedback exposes no internal paths, native errors, monitoring objects, or other applications' input

#### Scenario: Add and cancel an Action row
- **WHEN** the user selects Add below the Action list
- **THEN** one editable local row appears with type, shortcut, Action, and delete controls in the same column order as saved rows
- **THEN** no configuration is persisted until the user has supplied a complete valid candidate and explicitly saves it
- **THEN** Escape, cancel, or deleting the unsaved row discards it and returns focus to the Add entry without changing confirmed bindings

#### Scenario: Edit or delete a saved Action row
- **WHEN** the user edits a row's type, shortcut, or Action, or deletes that row
- **THEN** editing stays inline with compact save/cancel feedback, and a failed save keeps the candidate available for correction
- **THEN** changing an Action atomically removes the previous ID and adds the selected ID without overwriting another configured Action, including unavailable targets
- **THEN** deletion persists through the existing complete transaction; failure retains the saved row and success restores focus to a remaining list control

#### Scenario: Cancel inline recording from any focused control
- **WHEN** the user presses bare Escape while editing, acquiring a recording lease, recording, or correcting a failed save
- **THEN** the row returns to confirmed state or an unsaved draft is removed, recording is released, and focus returns to the row or Add entry
- **THEN** modified Escape and IME input retain existing behavior, and an already-submitted save keeps its pending guard

#### Scenario: Choose a legacy Launcher entry in the single row
- **WHEN** the Host reports unresolved v1 Launcher migration
- **THEN** the single Launcher row requires an explicit type choice and displays the corresponding retained candidate before saving
- **THEN** a localized explanation makes the unresolved state clear, Action mutations are disabled until resolution, and neither candidate is falsely shown as active

#### Scenario: Select a double-tap modifier directly
- **WHEN** the user selects or edits a modifier double tap for the Launcher or an Action
- **THEN** its key cell displays a modifier dropdown directly, without a recording input or start-recording action
- **THEN** selecting a modifier creates an unsaved candidate without acquiring or renewing a recording lease; switching from an active chord recording releases that lease
- **THEN** explicit save, uniqueness checks, migration resolution, Escape cancellation, and confirmed-state feedback retain their existing contracts

#### Scenario: Preview held chord keys while recording
- **WHEN** the user starts chord recording and presses or releases modifiers and primary keys
- **THEN** the key cell immediately displays the currently held supported modifiers and keys, including incomplete modifier-only prefixes
- **THEN** after all keys are released, the last complete valid candidate remains visible; native registered-chord candidates are also displayed immediately
- **THEN** a new recording does not present the old binding as a new successful capture; incomplete, multiple-primary-key, unknown, reserved, and IME input cannot become a new saved candidate
- **THEN** ending or blurring recording clears transient held-key state without changing confirmed bindings

### Requirement: Shortcut settings MUST locate monitoring issues at the affected bindings

Shortcut settings MUST distinguish missing permission, unavailable monitoring, active bindings and unavailable targets using confirmed saved bindings. Each affected double tap MUST identify its Launcher or Action target. Recovery controls belong only in affected groups and MUST NOT imply that a working chord needs changes.

#### Scenario: Only feature double taps lack permission

- **WHEN** the Launcher chord works and saved double Cmd for ConfigLens and double Ctrl for Translation both require permission
- **THEN** each Action row MUST identify its saved but unauthorized binding, with shared permission, settings navigation and recheck actions in Feature shortcuts
- **THEN** the Launcher row and application-local detach chord MUST NOT show a monitoring fault or ask the user to change their shortcut

#### Scenario: Launcher and Action double taps both require permission

- **WHEN** both groups contain unauthorized double taps and a separate Action target is unavailable
- **THEN** each affected group MUST offer nearby recovery controls sharing progress while preserving the repair explanation for a failed sole Launcher entry
- **THEN** the unavailable target MUST retain its own status, editing and clearing controls without promising that authorization will restore that Action

#### Scenario: Monitoring is unavailable

- **WHEN** the Host reports unavailable observation without a missing-permission status
- **THEN** the page MUST explain that double taps cannot currently execute and offer a recheck and guidance for persistent failure
- **THEN** the page MUST NOT infer either a grant or a denial or recommend repeated permission requests

#### Scenario: No confirmed double tap needs repair

- **WHEN** there are only chords, draft double taps or unavailable targets, or all relevant double taps are active
- **THEN** the page MUST omit unrelated permission controls, stale warnings and empty placeholders while preserving editing

### Requirement: Monitoring actions MUST provide explicit feedback and next steps

For user-initiated permission, navigation and recheck actions, settings MUST provide accessible progress and outcomes even if status is unchanged. Feedback MUST support English, Simplified Chinese, light and dark themes, keyboard use and assistive technology. Saving, accepting a navigation request or dismissing a prompt MUST NOT imply double-tap recovery.

#### Scenario: No prompt appears or permission is still missing

- **WHEN** a permission request completes with the binding still requiring access
- **THEN** the page MUST end its busy indication, explicitly report that this copy of lensX still lacks access, and offer Input Monitoring settings, the manual path and a recheck. A prior save message cannot stand in for the result
- **THEN** if the switch is already on, guidance MUST explain quitting and reopening lensX, then removing only the stale lensX entry if needed, adding the current app and restarting as prompted. It MUST NOT assert a signing mismatch or user denial

#### Scenario: The system accepts or rejects navigation

- **WHEN** the user chooses to open Input Monitoring settings
- **THEN** the page MUST distinguish a submitted request from failure and provide the localized System Settings → Privacy & Security → Input Monitoring path and a way to recheck after returning in either case
- **THEN** failure MUST allow retry without exposing native errors or private paths

#### Scenario: An operation fails or the user clicks repeatedly

- **WHEN** a user repeats a pending action, the Host call fails or a response fails validation
- **THEN** settings MUST prevent duplicate system interactions. On failure they MUST clear busy state, offer safe retry feedback and retain the last confirmed values without presenting them as a fresh result
- **THEN** monitoring feedback MUST NOT replace save errors, conflicts or unsubmitted ordinary edits

#### Scenario: Complete recovery with the keyboard or assistive technology

- **WHEN** the user operates the controls by keyboard in either supported language or theme or changes language or theme during feedback
- **THEN** controls MUST have distinguishable localized names and visible focus. Status MUST be available as text and accessible to assistive technology without relying on color
- **THEN** if recovery removes the focused action, focus MUST return to a usable control in the affected row without stealing focus from another control or app

### Requirement: Returning to Shortcuts MUST silently refresh monitoring status

Settings MUST obtain current double-tap status on return to a mounted Shortcuts page, re-entry or explicit recheck, even without a configuration revision change or status event. Refresh MUST preserve window behavior and editing safeguards.

#### Scenario: Access is restored before observation resumes

- **WHEN** a user returns from System Settings and the Host reports pending observation followed by a ready monitor
- **THEN** settings MUST keep the affected double taps inactive while pending, then clear their warnings and recovery controls and announce recovery after confirmation
- **THEN** the user MUST NOT have to save again. Return MUST NOT prompt, navigate back to settings, pull a hidden window forward or execute a binding

#### Scenario: Permission or monitoring remains unchanged

- **WHEN** the page regains focus or visibility or is reopened with unchanged status and the user requests another check
- **THEN** settings MUST coalesce concurrent return signals and keep accurate row status. A completed explicit check MUST state whether permission is still needed or observation is still unavailable and retain the relevant next step
- **THEN** ordinary drafts MUST survive within the mounted page while blur or hiding still cancels chord recording

#### Scenario: Late responses and navigation

- **WHEN** an old operation succeeds or fails after a newer status at the same revision, a section change, binding removal, closure or reopening
- **THEN** stale results MUST NOT restore old warnings, overwrite newer status, affect another page, change a draft or block new actions
- **THEN** a new page MUST use newly confirmed results without accumulating listeners or repeating authorization
