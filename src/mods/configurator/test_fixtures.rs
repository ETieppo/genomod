pub const SAMPLE_CONFIG: &str = "## Settings file was created by plugin Better Camera v1.2.3
## Plugin GUID: com.example.bettercamera

[Camera]

## Field of view in degrees
## Applies after restart
# Setting type: Single
# Default value: 90
# Acceptable value range: From 30 to 120
FieldOfView = 75.5

## Whether the camera shakes
# Setting type: Boolean
# Default value: true
ShakeEnabled = False

# Setting type: Int32
# Default value: 3
SmoothingFrames = 3

[Display]

# Setting type: QualityLevel
# Default value: Medium
# Acceptable values: Low, Medium, High
Quality = high

# Setting type: HudParts
# Default value: Health, Map
# Acceptable values: None, Health, Map, Compass
# Multiple values can be set at the same time by separating them with , (e.g. Debug, Warning)
Hud = Health, Compass

# Setting type: Byte
# Default value: 1
Opacity = lots

# Setting type: String
# Default value: 
Nickname = Hornet
";

pub fn string_list(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}
