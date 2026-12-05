# Google Cloud and Secret Manager

- The official crates read Application Default Credentials.
- The project chooses the fallback from Secret Manager to an environment variable.
- The library reads `GOOGLE_CLOUD_PROJECT`, which is a Google Cloud standard variable and not an app setting.
- An error does not hold the secret value or a parser error that can quote it.
- With no `GOOGLE_CLOUD_PROJECT`, a failed connection to the metadata server means that the process is not on Google Cloud, and the library does not try again. A different failure of the metadata server is tried 3 times.
