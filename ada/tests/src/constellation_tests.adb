with AUnit.Assertions;
with Ricemath_Sky.Constellations;

package body Constellation_Tests is

   use AUnit.Assertions;

   package C is new Ricemath_Sky.Constellations (Real, Sky);
   use type C.F.Equatorial_Results.Result;

   Pi : constant Real := Real (Sky.Pi_64);

   --  Made-up rows, as in tests/constellations.rs: north cap, two halves of
   --  a band, the rest.
   Table : constant C.Boundary_List :=
     [(0.0, 2.0 * Pi, 1.0, "Cap"),
      (0.0, 3.0, -0.5, "Eas"),
      (3.0, 2.0 * Pi, -0.5, "Wes"),
      (0.0, 2.0 * Pi, -Pi / 2.0, "Sou")];

   function Label (Ra, Dec : Real) return String is
      R : constant C.Match_Results.Result :=
        C.Constellation_At_B1875 (Ra, Dec, Table);
   begin
      if not R.Ok then
         return "error";
      end if;
      return (if R.Value.Has_Match then R.Value.Abbreviation else "none");
   end Label;

   --  Given made-up rows, when looking up B1875.0 places, then the first
   --  row with included low edges wins and the right ascension wraps.
   procedure Test_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      None : constant C.Boundary_List (1 .. 0) := [];
      E : constant C.Match_Results.Result :=
        C.Constellation_At_B1875 (1.0, 0.0, None);
   begin
      Assert (Label (2.0, 1.2) = "Cap", "cap");
      Assert (Label (2.0, 1.0) = "Cap", "cap edge");
      Assert (Label (2.0, 0.9) = "Eas", "east");
      Assert (Label (0.0, 0.0) = "Eas", "low ra edge");
      Assert (Label (3.0, 0.0) = "Wes", "west edge");
      Assert (Label (5.0, -0.6) = "Sou", "south");
      Assert (Label (2.0 * Pi + 4.0, 0.0) = "Wes", "wrap up");
      Assert (Label (-1.0, 0.0) = "Wes", "wrap down");
      Assert (E.Ok and then not E.Value.Has_Match, "empty table");
   end Test_Rows;

   --  Given one row for the whole sky, when looking up a J2000.0 place,
   --  then the label returns; a narrow row at the precessed place holds it.
   procedure Test_Precession (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      All_Sky : constant C.Boundary_List :=
        [1 => (0.0, 2.0 * Pi, -Pi / 2.0, "Aaa")];
      A : constant C.Match_Results.Result :=
        C.Constellation_At (1.0, 0.5, Sky.J2000, All_Sky);
      P : constant C.F.Equatorial_Results.Result :=
        C.F.Precess_Equatorial (1.0, 0.5, Sky.J2000, C.Jd_B1875);
      Eps : constant Real := (if Real'Digits > 10 then 1.0E-6 else 1.0E-4);
   begin
      Assert (A.Ok and then A.Value.Has_Match
              and then A.Value.Abbreviation = "Aaa", "all sky");
      Assert (P.Ok, "precess");
      declare
         Row : constant C.Boundary_List :=
           [1 => (P.Value.Right_Ascension - Eps, P.Value.Right_Ascension + Eps,
                  P.Value.Declination - Eps, "Hit")];
         H : constant C.Match_Results.Result :=
           C.Constellation_At (1.0, 0.5, Sky.J2000, Row);
         U : constant C.Match_Results.Result :=
           C.Constellation_At (1.0, 0.5, C.Jd_B1875, Row);
      begin
         Assert (H.Ok and then H.Value.Has_Match
                 and then H.Value.Abbreviation = "Hit", "precessed hit");
         Assert (U.Ok and then not U.Value.Has_Match, "unprecessed miss");
      end;
   end Test_Precession;

   function Bad_Name (R : C.Match_Results.Result) return String is
     (if R.Ok then "ok" else Ricemath_Sky.Image (R.Fault.Name));

   --  Given bad inputs, when looking up, then the named error follows the
   --  argument order.
   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Bad : constant C.Boundary_List :=
        [(0.0, 1.0, 0.0, "Aaa"), (0.0, 1.0, 0.5, "Bbb")];
      Empty_Row : constant C.Boundary_List := [1 => (1.0, 1.0, 0.0, "Aaa")];
      Wide_Row  : constant C.Boundary_List := [1 => (0.0, 7.0, 0.0, "Aaa")];
      Low_Row   : constant C.Boundary_List := [1 => (0.0, 1.0, -2.0, "Aaa")];
      Big : Real := Real'Last;
   begin
      Big := Big * Real'Max (2.0, Big / Big);
      Assert (Bad_Name (C.Constellation_At (Big, 9.0, Sky.J2000, Bad))
              = "right_ascension", "right_ascension first");
      Assert (Bad_Name (C.Constellation_At (0.0, 2.0, Sky.J2000, Bad))
              = "declination", "declination second");
      Assert (Bad_Name (C.Constellation_At (0.0, 0.0, Sky.J2000 + 1.0E9, Bad))
              = "jd_tt", "jd_tt third");
      Assert (Bad_Name (C.Constellation_At (0.0, 0.0, Sky.J2000, Bad))
              = "boundaries", "increasing dec_low");
      Assert (Bad_Name (C.Constellation_At (0.0, 0.0, Sky.J2000, Empty_Row))
              = "boundaries", "empty ra range");
      Assert (Bad_Name (C.Constellation_At (0.0, 0.0, Sky.J2000, Wide_Row))
              = "boundaries", "ra_high above 2 pi");
      Assert (Bad_Name (C.Constellation_At (0.0, 0.0, Sky.J2000, Low_Row))
              = "boundaries", "dec_low below -pi/2");
   end Test_Errors;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Rows'Unrestricted_Access,
                        "constellation rows");
      Register_Routine (T, Test_Precession'Unrestricted_Access,
                        "constellation precession");
      Register_Routine (T, Test_Errors'Unrestricted_Access,
                        "constellation errors and their order");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Constellations, digits" & Integer'Image (Real'Digits));
   end Name;

end Constellation_Tests;
