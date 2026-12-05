# Password hashes

- `verify_password` refuses only a password that is too long, so a change of the password rules does not lock out a user who has an old password.
- A password hash runs on a blocking thread, because Argon2 uses much CPU time.
