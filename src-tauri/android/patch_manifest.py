import re
import sys

path = sys.argv[1]
s = open(path, encoding="utf-8").read()

perms = """    <uses-permission android:name="android.permission.MANAGE_EXTERNAL_STORAGE" />
    <uses-permission android:name="android.permission.WRITE_EXTERNAL_STORAGE" android:maxSdkVersion="29" />
    <uses-permission android:name="android.permission.READ_EXTERNAL_STORAGE" android:maxSdkVersion="32" />
"""
if "MANAGE_EXTERNAL_STORAGE" not in s:
    s = s.replace('<uses-permission android:name="android.permission.INTERNET" />',
                  '<uses-permission android:name="android.permission.INTERNET" />\n' + perms, 1)
if "requestLegacyExternalStorage" not in s:
    s = re.sub(r"<application\b", '<application\n        android:requestLegacyExternalStorage="true"', s, count=1)

assert "MANAGE_EXTERNAL_STORAGE" in s and "requestLegacyExternalStorage" in s, "manifest non riconosciuto"
open(path, "w", encoding="utf-8").write(s)
print("manifest aggiornato:", path)
