# Google Cloud Storage

- The official crates own authentication, token refresh, and retries.
- `connect_with_adc` builds a URL signer. With no signer email, the signer is the account of the credentials, and that account must be a service account or the metadata server.
- `connect_public_with_adc` is for a public bucket. It builds no URL signer, so it works with any credentials. Its `sign_download_url` returns `SIGNER_MISSING`, and the caller uses `public_url`.
- `connect_anonymous` builds a client with anonymous credentials. It does not read Application Default Credentials, and it does not contact the metadata server. It builds no URL signer, so `sign_download_url` returns `SIGNER_MISSING` and the caller uses `public_url`.
- `connect_anonymous_with_endpoint` is the same client with a custom endpoint, for a local emulator or a mock server.
- An object name longer than 1024 bytes is refused, because GCS refuses a longer name.
- `merge_object_metadata` writes only when the metageneration did not change after the read, and it tries 3 times, so a concurrent write is not lost.
