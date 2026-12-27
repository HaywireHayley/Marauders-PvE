"""Checks of launcher/update.py's requests to GitHub, without a network: python launcher/test_update.py"""
import io
import json
import os
import ssl
import sys
import unittest
import urllib.error
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import update  # noqa: E402

RELEASE = {"tag_name": "public-test-20261225.69", "assets": [
    {"name": "MaraudersOffline-20261225.69.zip", "browser_download_url": "https://x/a.zip", "digest": "sha256:AB"}]}


def cert_error():
    e = ssl.SSLCertVerificationError(1, "certificate verify failed")
    e.verify_message = "unable to get local issuer certificate"
    return urllib.error.URLError(e)


class Requests(unittest.TestCase):
    def ask(self, *answers):
        """latest() with urlopen giving these answers in turn (an exception is raised). Returns (release, calls)."""
        answers = [a if isinstance(a, Exception) else io.BytesIO(json.dumps(a).encode()) for a in answers]
        with mock.patch("urllib.request.urlopen", side_effect=answers) as urlopen:
            return update.latest(), urlopen.call_args_list

    def test_an_unknown_root_is_retried_with_pips_and_still_verified(self):
        rel, calls = self.ask(cert_error(), RELEASE)
        self.assertEqual(rel["tag"], RELEASE["tag_name"])
        self.assertIsNone(update.last_error)
        context = calls[1].kwargs["context"]
        self.assertEqual(context.verify_mode, ssl.CERT_REQUIRED)
        self.assertTrue(context.check_hostname)

    def test_only_certificate_errors_are_retried(self):
        rel, calls = self.ask(urllib.error.URLError(OSError("no route")))
        self.assertIsNone(rel)
        self.assertEqual(len(calls), 1)

    def test_every_failure_says_why(self):
        limited = urllib.error.HTTPError("u", 403, "rate limit exceeded", {}, None)
        for answers, words in (((limited,), "limiting"), ((cert_error(), cert_error()), "certificate"),
                               ((urllib.error.URLError(TimeoutError()),), "too long"), ((TimeoutError(),), "too long"),
                               ((urllib.error.URLError(OSError("no route")),), "no route"),
                               (({"tag_name": "x", "assets": []},), "no download")):
            self.assertIsNone(self.ask(*answers)[0])
            self.assertIn(words, update.last_error)


if __name__ == "__main__":
    unittest.main()
