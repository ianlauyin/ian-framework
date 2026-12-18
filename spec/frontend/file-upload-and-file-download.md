# File upload and file download

- `uploadMultipartFile` and `downloadFile` send to the URL that the caller gives and do not add `/api`.
- `downloadFile` throws the same errors as `requestApiJson` for a response that is not ok.
- `downloadFile` revokes the object URL after 40 seconds, because FileSaver.js uses that delay to let the browser start the download.
