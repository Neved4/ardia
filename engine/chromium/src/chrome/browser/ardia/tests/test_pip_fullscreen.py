from pathlib import Path
import unittest


class PipFullscreenTests(unittest.TestCase):
    def test_left_double_click_toggles_native_fullscreen_and_restores_bounds(self):
        pip = Path(__file__).resolve().parents[1] / 'pip'
        source = (pip / 'ac_pip_window.cc').read_text()
        header = (pip / 'ac_pip_window.h').read_text()
        start = source.index('void ArdiaVideoOverlayWindow::OnMouseEvent(')
        end = source.index('\nvoid ArdiaVideoOverlayWindow::OnKeyEvent(', start)
        handler = source[start:end]
        start = source.index('void ArdiaVideoOverlayWindow::ToggleFullscreen(')
        end = source.index('\nvoid ArdiaVideoOverlayWindow::OnKeyEvent(', start)
        toggle = source[start:end]
        start = source.index('void ArdiaVideoOverlayWindow::MaybeSaveBounds(')
        end = source.index('\nvoid ArdiaVideoOverlayWindow::SavePendingBounds(', start)
        save = source[start:end]

        self.assertIn('event->GetClickCount() == 2', handler)
        self.assertIn('event->IsOnlyLeftMouseButton()', handler)
        self.assertIn('ToggleFullscreen();', handler)
        self.assertIn('VideoOverlayWindowViews::OnMouseEvent(event);', handler)
        self.assertIn('ac_fullscreen_restore_bounds_ = GetBounds();', toggle)
        self.assertIn('SetFullscreen(true);', toggle)
        self.assertIn('SetFullscreen(false);', toggle)
        self.assertIn('SetBounds(bounds);', toggle)
        self.assertIn('std::optional<gfx::Rect> ac_fullscreen_restore_bounds_;', header)
        self.assertIn('!ac_fullscreen_restore_bounds_', save)


if __name__ == '__main__':
    unittest.main()
