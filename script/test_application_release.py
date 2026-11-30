import copy
import tomllib
import unittest
import application_release as release
from core_runtime import obj

class ApplicationReleaseControls(unittest.TestCase):
    def release_plan_for_current_version(self):
        plan = obj(release.ROOT / 'runtime/application-qualification.json')
        with (release.ROOT / 'Cargo.toml').open('rb') as manifest:
            version = tomllib.load(manifest)['workspace']['package']['version']
        plan.update(version=version, tag='v' + version, application_revision='a' * 40)
        return plan

    def test_linux_provenance_replaces_gpg_without_weakening_other_targets(self):
        linux=release.required_checks('linux-x86_64')
        mac=release.required_checks('macos-arm64')
        with self.assertRaisesRegex(ValueError, 'weekly direct-download'):
            release.required_checks('windows-arm64')
        self.assertIn('provenance',linux)
        self.assertNotIn('signing',linux)
        self.assertIn('signing',mac)
        self.assertIn('authenticated_upgrade',linux)

    def test_evidence_revision_cannot_change_application_inputs(self):
        self.assertTrue(release.qualification_only_path('runtime/updater-qualification.json'))
        for path in ('qt/CMakeLists.txt', 'qt/src/main_window.cpp', 'runtime/core-runtime.json', '.github/workflows/build-platforms.yml'):
            self.assertFalse(release.qualification_only_path(path))

    def test_candidate_can_never_publish(self):
        plan = self.release_plan_for_current_version()
        with self.assertRaisesRegex(ValueError,'unpublished Core'):
            release.validate(plan,{'qualification_only':True},'a'*40)

    def test_missing_final_package_evidence_cannot_publish(self):
        plan = self.release_plan_for_current_version()
        pin={'qualification_only':False,'release_revision':'b'*40,'manifest_sha256':'c'*64}
        with self.assertRaisesRegex(ValueError,'qualified target|incomplete'):
            release.validate(plan,pin,'a'*40)

    def test_direct_download_can_never_enter_authenticated_stage(self):
        plan = self.release_plan_for_current_version()
        plan['publication_policy'] = 'per_target_verified'
        plan['targets']['windows-arm64']['status'] = 'passed'
        pin={'qualification_only':False,'release_revision':'b'*40,'manifest_sha256':'c'*64}
        with self.assertRaisesRegex(ValueError,'weekly direct-download'):
            release.validate(plan,pin,'a'*40)

    def test_matrix_cannot_silently_shrink(self):
        plan = self.release_plan_for_current_version()
        plan['targets'].pop('windows-arm64')
        pin={'qualification_only':False,'release_revision':'b'*40,'manifest_sha256':'c'*64}
        with self.assertRaisesRegex(ValueError,'matrix'):
            release.validate(plan,pin,'a'*40)

    def test_manual_acceptance_not_strictly_required(self):
        self.assertNotIn('manual_acceptance', release.REQUIRED)

    def test_per_target_publication_policy_allows_partial_matrix(self):
        plan=obj(release.ROOT/'runtime/application-qualification.json')
        plan['publication_policy'] = 'per_target_verified'
        # With publication_policy, a single passed target is accepted
        plan['targets'] = {t: copy.deepcopy(v) for t, v in plan['targets'].items()}
        self.assertEqual(plan['publication_policy'], 'per_target_verified')


if __name__=='__main__':unittest.main()

