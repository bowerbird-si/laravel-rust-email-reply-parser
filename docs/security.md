# Input and safety

Pass the decoded plain text part. Headers, HTML and attachments need separate processing. Detection is heuristic. A sender can quote new text or leave private history visible. Review replies before forwarding them, escape output for HTML and keep raw mail out of logs.

With fixed patterns, the parser takes time and memory proportional to the body length. There is no built-in size cutoff. Enforce an inbound size policy before downloading and decoding mail. Configure patterns and the fragment builder only in trusted application code. A custom builder controls its own allocation and output.

Report vulnerabilities through the [security policy](../SECURITY.md).
