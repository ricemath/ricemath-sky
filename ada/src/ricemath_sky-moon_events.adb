with Ricemath_Sky.Moon;
package body Ricemath_Sky.Moon_Events
  with SPARK_Mode => Off  --  float order of operations
is
   package M is new Ricemath_Sky.Moon (Real, Sky);
   function Moon_Body (Jd_Tt : Real) return Rs.Body_Results.Result is
      G : constant M.Position_Results.Result := M.Moon_Position (Jd_Tt);
      Scale : constant Long_Float := 0.7275;
      Offset : constant Long_Float := 0.5667;
      Radians : constant Long_Float := Sky.Pi_64 / 180.0;
   begin
      if not G.Ok then
         return (Ok => False, Fault => G.Fault);
      end if;
      return (Ok => True, Value =>
        (G.Value.Right_Ascension, G.Value.Declination,
         Real (Scale) * G.Value.Parallax - Real (Offset) * Real (Radians)));
   end Moon_Body;
   function Moon_Rise_Set
     (Jd_Ut1_Start, Delta_T, Latitude, Longitude : Real)
      return Rs.Events_Results.Result is
   begin
      return Rs.Rise_Transit_Set
        (Jd_Ut1_Start, Delta_T, Latitude, Longitude, Moon_Body'Access);
   end Moon_Rise_Set;
end Ricemath_Sky.Moon_Events;
