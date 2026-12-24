# Data Model

## Graph-Based Document Representation

Unlike traditional parsers that work with document trees, IWE represents text as a **directed graph** where every **header**, **paragraph**, **list**, **list item**, **code block**, **table**, and **reference** becomes a **node**. A list item is stored as a section node, the same kind a header creates, so its nested content hangs under it the way a section's content hangs under its header. Each node can have up to two primary forward relationships:

- **next-element** (the `next` field in code): Points to the sibling node at the same hierarchical level
- **child-element** (the `child` field in code): Points to the first child node (for container elements)

Every node except the document root also keeps a `prev` back-pointer to the node before it — its previous sibling, or its parent when it is the first child — so the structure can be walked in both directions.

This creates a hybrid tree-graph structure that preserves both document hierarchy and enables complex cross-document relationships.

![](documents-as-binary-tree.png)

Structure and text content are stored separately: nodes capture the document hierarchy and relationships, while the text itself lives in a separate content store. This keeps graph operations fast and lets structural changes happen without copying text around.
