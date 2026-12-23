import importlib.util
from pathlib import Path
import unittest
import sys

SCRIPT = Path(__file__).with_name("ismypchot.py")
SPEC = importlib.util.spec_from_file_location("ismypchot", SCRIPT)
app = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = app
SPEC.loader.exec_module(app)

class TemperatureLogicTests(unittest.TestCase):
    def test_missing_sensors_are_conservatively_yes(self):
        self.assertTrue(app.is_hot([]))

    def test_component_thresholds(self):
        self.assertFalse(app.is_hot([app.Reading("cpu", 91.9)]))
        self.assertTrue(app.is_hot([app.Reading("cpu", 92.0)]))
        self.assertTrue(app.is_hot([app.Reading("nvme", 70.0)]))

    def test_hysteresis(self):
        self.assertTrue(app.is_hot([app.Reading("cpu", 89.0)], was_hot=True))
        self.assertFalse(app.is_hot([app.Reading("cpu", 86.9)], was_hot=True))

    def test_sensor_classification(self):
        self.assertEqual(app.classify("nvme-pci"), "nvme")
        self.assertEqual(app.classify("amdgpu"), "gpu")
        self.assertEqual(app.classify("coretemp"), "cpu")
        self.assertEqual(app.classify("acpitz"), "acpi")

    def test_invalid_temperatures(self):
        self.assertFalse(app.valid_temperature(float("nan")))
        self.assertFalse(app.valid_temperature(float("inf")))
        self.assertFalse(app.valid_temperature(151.0))

if __name__ == "__main__":
    unittest.main()
