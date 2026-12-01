using System.ComponentModel;
using System.Runtime.InteropServices;
using p5rpc.freecam.Template.Configuration;
using Reloaded.Mod.Interfaces.Structs;

namespace p5rpc.freecam.Configuration;

public class Config : Configurable<Config>
{
    [DisplayName("Enable first-person inspection")]
    [Description("Allows the first-person toggle. The F4 Freecam remains available separately.")]
    [DefaultValue(true)]
    public bool InspectionEnabled { get; set; } = true;

    [DisplayName("Keyboard toggle")]
    [DefaultValue(InspectionKey.F5)]
    public InspectionKey ToggleKey { get; set; } = InspectionKey.F5;

    [DisplayName("Mouse sensitivity")]
    [Description("Radians per Windows cursor pixel. Larger values turn faster.")]
    [DefaultValue(0.003)]
    [SliderControlParams(minimum: 0.001, maximum: 0.012, smallChange: 0.0005)]
    public double MouseSensitivity { get; set; } = 0.003;

    [DisplayName("Gamepad toggle")]
    [Description("View is the default. RightStick and Disabled are alternatives.")]
    [DefaultValue(InspectionPadButton.View)]
    public InspectionPadButton GamepadToggle { get; set; } = InspectionPadButton.View;

    [DisplayName("Right stick sensitivity")]
    [Description("Maximum turn speed in radians per second.")]
    [DefaultValue(2.4)]
    [SliderControlParams(minimum: 0.3, maximum: 6.0, smallChange: 0.1)]
    public double StickSensitivity { get; set; } = 2.4;

    [DisplayName("Right stick dead zone")]
    [Description("Fraction of the stick radius ignored around the center.")]
    [DefaultValue(0.24)]
    [SliderControlParams(minimum: 0.05, maximum: 0.60, smallChange: 0.01)]
    public double StickDeadZone { get; set; } = 0.24;

    internal void ApplyInspection() => configure_inspection(
        InspectionEnabled ? 1u : 0u, (int)ToggleKey, (float)MouseSensitivity,
        (float)StickSensitivity, (float)StickDeadZone, (ushort)GamepadToggle);

    [DllImport("p5r_freecam", ExactSpelling = true)]
    private static extern void configure_inspection(
        uint enabled, int toggleKey, float mouseScale, float stickSpeed, float deadZone, ushort padButton);

    public enum InspectionKey
    {
        F5 = 0x74, F6, F7, F8, F10 = 0x79, F11, F12
    }

    public enum InspectionPadButton
    {
        Disabled = 0,
        View = 0x0020,
        RightStick = 0x0080
    }
}

public class ConfiguratorMixin : ConfiguratorMixinBase { }
