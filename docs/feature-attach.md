# Linking and Note Templates

The "attach" code action allows you to link content under your cursor to another document. This feature is perfect for creating daily notes, collecting ideas in an inbox, or organizing thoughts into topic-specific documents.

Note: Enable [Inlay Hints](feature-inlay-hints.md) to see the action results immediately. (the list of backlinks will be updated automatically)

## How It Works

When you place your cursor on an [inclusion link](inclusion-links.md) or on an inline link inside a paragraph and trigger a code action, IWE can:

1.  **Create or open** a target file based on your configuration
2.  **Add** an inclusion link to the linked document to the target file

The target file is determined by templates you configure, allowing for dynamic file creation based on dates or static collection files.

## Common Use Cases

### Daily Note Collection

Automatically link interesting thoughts, tasks, or notes to today's daily note:

``` toml
[actions.daily]
type = "attach"
title = "Add to Daily Note"
key_template = "daily/{{today}}"
document_template = "# Daily Note - {{today}}\n\n{{content}}\n\n"
```

**Workflow:**

1.  While reading or writing, place cursor on a link to a note
2.  Trigger code action and select "Add to Daily Note"
3.  An inclusion link to the note is added to `daily/2024-01-15.md` (or the file is created if it doesn't exist)
4.  Continue your work knowing the important bits are captured

### Inbox System

Create an inbox for collecting random thoughts and ideas:

``` toml
[actions.inbox]
type = "attach"
title = "Send to Inbox"
key_template = "inbox"
document_template = "# Inbox\n\n{{content}}\n\n"
```

**Workflow:**

1.  Come across something interesting while working
2.  Place cursor on a link to it and select "Send to Inbox"
3.  All collected items accumulate in a single `inbox.md` file
4.  Review and organize your inbox regularly

### Topic Collections

Organize content by themes or projects:

``` toml
[actions.research]
type = "attach"
title = "Add to Research Notes"
key_template = "research/general"
document_template = "# Research Notes\n\n{{content}}\n\n"

[actions.meeting_notes]
type = "attach"
title = "Add to Meeting Notes"
key_template = "meetings/{{today}}"
document_template = "# Meeting Notes - {{today}}\n\n{{content}}\n\n"
```

## File Creation Behavior

- **New files**: If the target file doesn't exist, it's created with the `document_template` content
- **Existing files**: The inclusion link is added to the first section, after its content and before its first subheader; if the file has no header, it is appended to the end
- **Duplicate prevention**: If the target file already has an inclusion link to the same document, the code action will not be suggested

## Template Variables

Attach actions support these template variables:

- `{{today}}`: Current date formatted using your configured date format
  - In `key_template`: Uses `workspace.date_format` (default: `"%Y-%m-%d"`) and `workspace.locale`
  - In `document_template`: Uses the active format's options — `markdown.date_format` or `djot.date_format` (default: `"%b %d, %Y"`) and `markdown.locale` or `djot.locale`
- `{{now}}`: Current date and time
  - In `key_template`: Uses `workspace.time_format`, falling back to `workspace.date_format`
  - In `document_template`: Uses `markdown.time_format` or `djot.time_format`, falling back to the matching `date_format`
- `{{content}}`: The actual content being attached (only in `document_template`)

The same rules apply in the editor code action, `iwe attach`, and the MCP `iwe_attach` tool.

## Editor Integration

The attach code action appears in your editor's code action menu (usually triggered by Ctrl+. or Cmd+.) when:

1.  Your cursor is positioned on an inclusion link or an inline link to an existing document
2.  You have attach actions configured in your `.iwe/config.toml`

## Best Practices

### 1. Start Simple

Begin with a basic daily note or inbox system:

``` toml
[actions.capture]
type = "attach"
title = "Quick Capture"
key_template = "capture"
document_template = "# Capture\n\n{{content}}\n"
```

### 2. Use Descriptive Titles

Make it clear what each action does:

``` toml
title = "Add to Today's Notes"    # Good
title = "Attach"                  # Less clear
```

### 3. Consider File Organization

Use path separators in key templates to organize files:

``` toml
key_template = "daily/{{today}}"      # Creates files in daily/ folder
key_template = "projects/{{today}}"   # Creates files in projects/ folder
```

## Integration with PKM Workflows

The attach action works well with common Personal Knowledge Management approaches:

- **GTD (Getting Things Done)**: Use inbox actions for quick capture
- **Zettelkasten**: Create topic-specific collections and daily notes
- **PARA Method**: Organize attachments into Projects, Areas, Resources, Archives folders
- **Daily Notes**: Build a consistent journaling practice with date-based collection
