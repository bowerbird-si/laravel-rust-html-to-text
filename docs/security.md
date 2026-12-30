# Input limits

Conversion accepts up to 2 MiB of input and 256 open elements. Each text buffer holds up to 4 MiB. Closing elements can process up to 32 MiB of accumulated child text. Keep the charset list within 256 bytes.

Treat the result as untrusted text. Escape it before displaying it in HTML. The mail helper retains the original HTML. Use trusted templates and validate destinations separately. The converter fetches no images or links.

See the [security policy](../SECURITY.md) for private reporting.
