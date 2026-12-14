with AUnit.Assertions;
with AUnit.Test_Cases.Registration;

package body Constants_Tests is

   use AUnit.Assertions;

   procedure Check (Got : Real; Expected : Long_Float; What : String) is
   begin
      Assert (Got = Real (Expected), What & " differs from the Rust value");
   end Check;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check (Sky.J2000, 2_451_545.0, "J2000");
      Check (Sky.Days_Per_Julian_Century, 36_525.0, "DAYS_PER_JULIAN_CENTURY");
      Check (Sky.Seconds_Per_Day, 86_400.0, "SECONDS_PER_DAY");
      Check (Sky.Jd_Span, 365_250.0, "JD_SPAN");
      Check (Sky.Jd_Calendar_Min, -1_930_999.5, "JD_CALENDAR_MIN");
      Check (Sky.Jd_Calendar_End, 5_373_484.5, "JD_CALENDAR_END");
      Check
        (Sky.Earth_Equatorial_Radius_Km, 6_378.14,
         "EARTH_EQUATORIAL_RADIUS_KM");
      Check (Sky.Earth_Flattening, 1.0 / 298.257, "EARTH_FLATTENING");
      Check
        (Sky.Astronomical_Unit_Km, 149_597_870.7, "ASTRONOMICAL_UNIT_KM");
   end Test_Constants;

   procedure Test_Rise_Set_Altitude
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Pi : constant Long_Float := 3.141592653589793;
   begin
      Check
        (Sky.Sun_Rise_Set_Altitude, -50.0 / 60.0 * (Pi / 180.0),
         "SUN_RISE_SET_ALTITUDE");
      Assert
        (Sky.Sun_Rise_Set_Altitude < 0.0
         and then Sky.Sun_Rise_Set_Altitude > -0.0146,
         "SUN_RISE_SET_ALTITUDE is not about -0.0145 rad");
   end Test_Rise_Set_Altitude;

   overriding
   procedure Register_Tests (T : in out Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Constants'Access, "public constants");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Rise_Set_Altitude'Access, "rise and set altitude");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Constants, digits" & Integer'Image (Real'Digits));
   end Name;

end Constants_Tests;
