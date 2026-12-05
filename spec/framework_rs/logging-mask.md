# Logging: mask

- The default mask patterns hide a credential in a field name and in a name-value pair, because the access log records the query and the JSON body.
- A name-value pair is `name=value`, a JSON member, or a name, a colon, a space, and the text to the end of the line. The mask replaces the full pair.
- In a string value and in `error_message`, the mask replaces only a name-value pair, so a path, an error code, or a file name that contains a pattern stays.
- The mask does not change `action`.
