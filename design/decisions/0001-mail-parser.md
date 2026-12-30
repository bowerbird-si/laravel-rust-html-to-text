# Keep table text in source order

PHP uses DOMDocument. A full HTML5 tree can move text before a table even when the sender placed it after a row. A receipt can change meaning if a total appears before the order.

We compared direct conversion with conversion after an HTML5 parse and serialization. Unclosed paragraphs, nested table cells, Office conditional comments and a missing body produced the same text in both paths. For `<table><tr><td>Tea</td></tr>After</table>`, direct conversion returned `TeaAfter`. The HTML5 path put `After` on a line above `Tea`.

Use an HTML tokenizer and keep a stack of open elements. Close omitted cells, rows, list items and paragraphs at their boundaries. Remember the last visible sibling and the offset before a final break. This preserves the source order and avoids scanning forward across whitespace.

A message can have several fragments after an explicit closing HTML tag. Treat them as fragments. DOMDocument may synthesize paragraphs there. In a comparison of 3,000 generated messages, the 16 different results were line breaks in messages with content outside a closed HTML root. The after-root fixture records one such case.

Decode the supplied bytes once. A stray meta tag in pasted content should not reinterpret an already decoded message. See the migration guide for encoding examples.
