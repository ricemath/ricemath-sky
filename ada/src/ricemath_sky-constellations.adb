with Ricemath_Sky.Math;
package body Ricemath_Sky.Constellations
  with SPARK_Mode => Off  --  float comparisons
is

   package M is new Ricemath_Sky.Math (Real);

   Half_Pi : constant Real := Real (Sky.Pi_64 / 2.0);
   Two_Pi  : constant Real := Real (Sky.Pi_64 * 2.0);

   function Check_Boundaries (Rows : Boundary_List) return Error is
      Previous : Real := Half_Pi;
   begin
      for Row of Rows loop
         if not (Row.Ra_Low >= 0.0 and then Row.Ra_Low < Row.Ra_High
                 and then Row.Ra_High <= Two_Pi)
         then
            return Invalid
              ("boundaries", "each row needs 0 <= ra_low < ra_high <= 2 pi");
         end if;
         if not (Row.Dec_Low >= -Half_Pi and then Row.Dec_Low <= Previous)
         then
            return Invalid
              ("boundaries",
               "dec_low must be in [-pi/2, pi/2] and must not increase");
         end if;
         Previous := Row.Dec_Low;
      end loop;
      return (Kind => Ok);
   end Check_Boundaries;

   function Look_Up
     (Ra, Dec : Real; Rows : Boundary_List) return Match_Results.Result is
   begin
      for Row of Rows loop
         if Dec >= Row.Dec_Low and then Ra >= Row.Ra_Low
           and then Ra < Row.Ra_High
         then
            return (Ok => True, Value => (True, Row.Abbreviation));
         end if;
      end loop;
      return (Ok => True, Value => (False, "   "));
   end Look_Up;

   function Constellation_At_B1875
     (Right_Ascension, Declination : Real; Boundaries : Boundary_List)
      return Match_Results.Result
   is
      E : constant Error :=
        F.First ([F.Check_Finite ("right_ascension", Right_Ascension),
                  F.Check_Latitude ("declination", Declination),
                  Check_Boundaries (Boundaries)]);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      return Look_Up (M.Wrap_Tau (Right_Ascension), Declination, Boundaries);
   end Constellation_At_B1875;

   function Constellation_At
     (Right_Ascension, Declination, Jd_Tt : Real; Boundaries : Boundary_List)
      return Match_Results.Result
   is
      E : constant Error :=
        F.First ([F.Check_Finite ("right_ascension", Right_Ascension),
                  F.Check_Latitude ("declination", Declination),
                  F.Check_Jd ("jd_tt", Jd_Tt)]);
   begin
      if E.Kind /= Ok then
         return (Ok => False, Fault => E);
      end if;
      declare
         P : constant F.Equatorial_Results.Result :=
           F.Precess_Equatorial
             (Right_Ascension, Declination, Jd_Tt, Jd_B1875);
      begin
         if not P.Ok then
            return (Ok => False, Fault => P.Fault);
         end if;
         return Constellation_At_B1875
           (P.Value.Right_Ascension, P.Value.Declination, Boundaries);
      end;
   end Constellation_At;

end Ricemath_Sky.Constellations;
