# Python component index

Generated from the repository's Python contracts (manifest version 0.8.0) and tested catalog specimens.
Run `uv run --only-group docs python scripts/generate-docs.py` in the library checkout to regenerate.

Read only the families relevant to the task. Each includes complete runnable examples,
properties, events, constructor-only fields and limits. Rust Kit methods do not imply Python methods.
These contracts follow the repository manifest; check [release status and coverage](coverage.md) against your installed version.
See [composition](composition.md), [state/events](state-and-events.md) and [styling](styling.md) for shared contracts.

| Family | Python controls |
| --- | --- |
| [Layout](components/layout.md) | Column, Row, Container, Scroll, GroupBox, Toolbar, StatusBar, Resizable, GridLayout, GridItem |
| [Text and buttons](components/text-and-buttons.md) | Label, Button, DropdownMenu, CommandPalette, Link, Clipboard, Icon, Kbd, Separator |
| [Forms](components/forms.md) | Form, Field |
| [Inputs](components/inputs.md) | TextInput, TextArea, NumberInput, OtpInput, Editor |
| [Selection](components/selection.md) | Checkbox, Switch, Radio, Toggle, RadioGroup, Select, Combobox, MultiSelect, Slider, Rating |
| [Navigation](components/navigation.md) | Tabs, Sidebar, Breadcrumb, Stepper, Pagination |
| [Data](components/data.md) | List, Table, Tree, DescriptionList |
| [Charts](components/charts.md) | LineChart, AreaChart, BarChart, PieChart, CandlestickChart |
| [Date, time and color](components/date-time-and-color.md) | Calendar, DatePicker, TimeField, ColorPicker |
| [Feedback](components/feedback.md) | Progress, ProgressCircle, Spinner, Skeleton, Shimmer, Alert, Empty |
| [Content](components/content.md) | Tag, Badge, Avatar, Image, Diff, Markdown, Html, Bubble, Message, Marker, Attachment |
| [Disclosure](components/disclosure.md) | Collapsible, Accordion, Carousel |
| [Overlays](components/overlays.md) | Tooltip, Popover, HoverCard, Dialog, Sheet |
