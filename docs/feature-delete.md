# Delete Action

The delete action allows you to cleanly remove a referenced section and automatically update all files that reference it.

## How It Works

When you place your cursor on an [inclusion link](inclusion-links.md) (like `[Important Topic](file)` on its own line) or on an inline link inside a paragraph and trigger the delete action, IWE will:

1.  **Delete the target file** - The linked document is completely removed
2.  **Clean up inclusion links** - All inclusion links to the deleted section are removed from other files
3.  **Convert inline links** - Inline links to the deleted section are converted to plain text, preserving readability

## Usage

1.  Position your cursor on an inclusion link or an inline link in your markdown file
2.  Open the code actions menu (typically `Ctrl+.` or `Cmd+.`)
3.  Select "Delete" from the refactor actions

## Example

**Before deletion:**

``` markdown
# My Notes

Some text with an inline link to [Important Topic](file).

[Important Topic](file)
```

**After deleting through the inclusion link `[Important Topic](file)` (or through the inline link):**

``` markdown
# My Notes

Some text with an inline link to Important Topic.
```

The linked file `file.md` is completely deleted, the inclusion link is removed, and the inline link becomes plain text.

## When Delete Action Is Available

- The delete action appears when your cursor is on an **inclusion link** or on an **inline link** to a document
- It will not appear on regular text outside a link, headers, or other content types
- The action ensures safe deletion by updating all referencing files automatically

## Command Line Usage

You can also delete documents using the CLI:

``` bash
# Delete a single document
iwe delete my-document

# Preview changes first
iwe delete my-document --dry-run

# Get affected document keys
iwe delete my-document -f keys

# Bulk delete by filter
iwe delete --filter 'status: archived'
```

`iwe delete` does not prompt before writing — pass `--dry-run` first if you want to inspect the matched set. See [IWE Delete](cli-delete.md) and the [Query Language](query-language.md) reference for filter syntax.
