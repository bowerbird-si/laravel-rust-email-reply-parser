# Matching decoded bodies

EmailParser performs one folding pass per header expression, then reads lines in reverse. Keep this order even when two patterns could recognize the same text. Match Unicode rules only on valid UTF-8 subjects. Byte rules count bytes in the prefix and body. For the first five patterns use a bounded scan to honor word boundaries, negative lookahead and greedy prefixes.

Store the original expressions so applications can read, extend and restore the list. Compile custom expressions in the native engine before accepting the new settings. Applications supply trusted configuration. They own the cost of custom builders.

Start each parse with fresh state. Accumulate fragments backwards and reverse once. Builders see the original normalized lines before the leading newline is removed.
