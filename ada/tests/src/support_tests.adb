with AUnit.Assertions; use AUnit.Assertions;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Fixtures;
with Ricemath_Sky.Math;

package body Support_Tests is
   use type Fixtures.Number_Kind;
   package M is new Ricemath_Sky.Math (Long_Float);
   package F is new Ricemath_Sky.Math (Float);

   --  Given the shared TSV, when read, then its shape equals the Go reader.
   procedure Reader (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixtures.Table :=
        Fixtures.Read ("../tests/fixtures/values.tsv");
   begin
      Assert (Natural (Table.Rows.Length) = 3484, "Go row count");
      Assert (Natural (Table.Columns.Length) = 15, "Go column count");
      Assert (Fixtures.Col (Table, "function") = 1, "named column");
      Assert (Fixtures.Col (Table, "x") = 15, "last column");
      Assert (Fixtures.Col (Table, "missing") = 0, "missing column");
   end Reader;

   --  Given malformed rows, when parsed, then the error names the line.
   procedure Bad_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : Fixtures.Table;
      Tab : constant Character := ASCII.HT;
      procedure Reject (Line : String) is
      begin
         Fixtures.Append_Line (Table, Line, 7);
         Assert (False, "bad row accepted");
      exception
         when E : Fixtures.Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 7") > 0,
               "missing line number");
      end Reject;
   begin
      Fixtures.Append_Line (Table, "# comment", 1);
      Fixtures.Append_Line (Table, "a" & Tab & "b", 2);
      Reject ("1");
      Reject ("1" & Tab & "2" & Tab & "3");
      Fixtures.Append_Line (Table, Tab & "", 8);
      Assert (Table.Rows.First_Element.Fields.Element (1) = "",
              "empty field lost");
      Assert (Fixtures.Parse ("nan").Kind = Fixtures.Not_A_Number, "NaN");
      Assert (Fixtures.Parse ("inf").Kind = Fixtures.Positive_Infinity, "inf");
      Assert (Fixtures.Parse ("-inf").Kind = Fixtures.Negative_Infinity,
              "negative inf");
      Assert (Fixtures.Parse ("-").Kind = Fixtures.Missing, "absent");
      Assert (Fixtures.Parse ("1.25").Data = 1.25, "decimal");
   end Bad_Rows;

   --  Given Go helper inputs, when evaluated, then the tolerance is met.
   procedure Math_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Pi : constant Long_Float := 3.141592653589793;
   begin
      Assert (abs (M.Deg_To_Rad (540.0) - Pi) <= 4.0 * 2.0**(-52),
              "degrees");
      Assert (abs (M.Deg_To_Rad (-90.0) + Pi / 2.0) < 1.0e-15,
              "negative degrees");
      Assert (abs (M.Wrap_Tau (-Pi / 2.0) - 1.5 * Pi) < 2.0e-15,
              "wrap");
      Assert (F.Deg_To_Rad (540.0) = Float (Pi), "Float instance");
      Assert (M.Modulo (1.0e300, 360.0) < 360.0, "large remainder");
      Assert (M.Modulo (-5.0, 3.0) = -2.0, "remainder sign");
      Assert (M.Modulo (5.0, -3.0) = 2.0, "negative divisor");
      Assert (M.Hypot (0.0, 0.0) = 0.0, "zero hypot");
      Assert (M.Atan2 (-0.0, -0.0) = -Pi, "signed zero atan2");
      Assert (Long_Float'Copy_Sign (1.0, M.Wrap_Tau (-0.0)) < 0.0,
              "signed zero wrap");
      Assert (M.Fma (1.0 + 2.0**(-27), 1.0 - 2.0**(-27), -1.0)
              = -2.0**(-54), "fused cancellation");
      Assert (F.Fma (1.0 + 2.0**(-13), 1.0 - 2.0**(-13), -1.0)
              = -2.0**(-26), "Float fused cancellation");
      Assert (M.Hypot (3.0, 4.0) = 5.0, "hypot");
      Assert (M.Hypot (1.0e300, 1.0e300) < Long_Float'Last,
              "hypot overflow");
      Assert (M.Floor (-1.25) = -2.0, "floor");
      Assert (M.Sqrt (4.0) = 2.0, "sqrt");
      Assert (abs (M.Sin (Pi / 2.0) - 1.0) < 1.0e-15, "sin");
      Assert (abs M.Cos (Pi / 2.0) < 1.0e-15, "cos");
      Assert (abs M.Tan (0.0) < 1.0e-15, "tan");
      Assert (abs (M.Asin (1.0) - Pi / 2.0) < 1.0e-15, "asin");
      Assert (abs (M.Atan2 (1.0, -1.0) - 0.75 * Pi) < 1.0e-15,
              "atan2 quadrant");
   end Math_Helpers;

   --  Given Float inputs, when evaluated, then float precision is retained.
   procedure Float_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Pi : constant Float := Float (3.141592653589793);
   begin
      Assert (abs (F.Sin (Pi / 2.0) - 1.0) < 1.0e-6, "Float sin");
      Assert (abs F.Cos (Pi / 2.0) < 1.0e-6, "Float cos");
      Assert (F.Tan (0.0) = 0.0, "Float tan");
      Assert (abs (F.Asin (1.0) - Pi / 2.0) < 1.0e-6, "Float asin");
      Assert (abs (F.Atan2 (1.0, -1.0) - 0.75 * Pi) < 1.0e-6,
              "Float atan2");
      Assert (F.Floor (-1.25) = -2.0, "Float floor");
      Assert (F.Sqrt (4.0) = 2.0, "Float sqrt");
      Assert (F.Hypot (3.0, 4.0) = 5.0, "Float hypot");
      Assert (F.Modulo (-5.0, 3.0) = -2.0, "Float remainder");
      Assert (abs (F.Wrap_Tau (-Pi / 2.0) - 1.5 * Pi) < 1.0e-6,
              "Float wrap");
   end Float_Helpers;

   --  Given Go illumination inputs, when cos is used, then row bounds hold.
   procedure Fixture_Math (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixtures.Table :=
        Fixtures.Read ("../tests/fixtures/values.tsv");
      Counts : Fixtures.Report;
   begin
      for R of Table.Rows loop
         if Fixtures.Field (Table, R, "function") = "illuminated_fraction"
           and then Fixtures.Field (Table, R, "error") = "-"
         then
            declare
               A : constant Fixtures.Numbers := Fixtures.Args (Table, R);
               C : constant Long_Float := M.Cos (A (1).Data / 2.0);
               Got : constant Fixtures.Outcome :=
                 ((Fixtures.Finite, C * C), (Kind => Ricemath_Sky.Ok));
            begin
               Fixtures.Check_Row (Table, R, Got, Counts);
            end;
         end if;
      end loop;
      Assert (Counts.Rows > 0 and Counts.Failed = 0,
              "elementary function fixture tolerance");
   end Fixture_Math;

   --  Given every fixture row, when replayed, then result rules are enforced.
   procedure Replay_Rules (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixtures.Table :=
        Fixtures.Read ("../tests/fixtures/values.tsv");
      Counts, Bad : Fixtures.Report;
      Seen_Error, Seen_Absent, Seen_X, Seen_Exact : Boolean := False;
      Seen_Angle : Boolean := False;
      function Oracle (Tab : Fixtures.Table; R : Fixtures.Row)
         return Fixtures.Outcome
      is
         Want : constant String := Fixtures.Field (Tab, R, "error");
         Result : Fixtures.Outcome;
      begin
         if Want = "Absent" then
            null;
         elsif Want = "NoValue" then
            Result.Fault := Ricemath_Sky.No_Value_Error ("test");
         elsif Want /= "-" then
            Result.Fault := Ricemath_Sky.Invalid
              (Want (Want'First + 13 .. Want'Last), "test");
         else
            Result.Value := Fixtures.Parse (Fixtures.Field (Tab, R, "o"));
         end if;
         return Result;
      end Oracle;
   begin
      for R of Table.Rows loop
         declare
            Got : Fixtures.Outcome := Oracle (Table, R);
            Args : constant Fixtures.Numbers := Fixtures.Args (Table, R);
            Want : constant String := Fixtures.Field (Table, R, "error");
         begin
            Assert (Args'Length <= 7, "argument count");
            Fixtures.Check_Row (Table, R, Got, Counts);
            if Want = "Absent" then
               Seen_Absent := True;
               Got.Value := (Fixtures.Finite, 0.0);
            elsif Want /= "-" then
               Seen_Error := True;
               Got.Fault := (Kind => Ricemath_Sky.Ok);
            else
               Seen_X := Seen_X or Fixtures.Field (Table, R, "x") /= "-";
               Seen_Exact := Seen_Exact
                 or Fixtures.Parse (Fixtures.Field (Table, R, "tol")).Data
                   = 0.0;
               Seen_Angle := Seen_Angle
                 or Fixtures.Field (Table, R, "period") = "tau";
               Got.Value.Kind := Fixtures.Not_A_Number;
            end if;
            Fixtures.Check_Row (Table, R, Got, Bad);
         end;
      end loop;
      Assert (Counts.Rows = 3484 and then Counts.Failed = 0,
              "oracle replay");
      Assert (Bad.Failed = Counts.Rows, "wrong outputs accepted");
      Assert (Seen_Error and Seen_Absent and Seen_X and Seen_Exact
              and Seen_Angle, "missing replay case");
      Counts := Fixtures.Replay (Table, "tt_from_ut1", Oracle'Access);
      Assert (Counts.Rows > 0 and Counts.Failed = 0, "callback replay");
      Assert (abs Fixtures.Difference
                (0.1, 2.0 * 3.141592653589793 - 0.1, "tau") < 0.21,
              "angle difference");
   end Replay_Rules;

   --  Given finite wrong values, when checked, then each row bound rejects.
   procedure Bound_Guards (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixtures.Table :=
        Fixtures.Read ("../tests/fixtures/values.tsv");
      Bad, Wrapped, Names : Fixtures.Report;
   begin
      for R of Table.Rows loop
         declare
            Want : constant String := Fixtures.Field (Table, R, "error");
            Got : Fixtures.Outcome;
         begin
            if Want = "-" then
               declare
                  O : constant Long_Float :=
                    Fixtures.Parse (Fixtures.Field (Table, R, "o")).Data;
                  Tol : constant Long_Float :=
                    Fixtures.Parse (Fixtures.Field (Table, R, "tol")).Data;
               begin
                  Got.Value :=
                    (Fixtures.Finite, O + Long_Float'Max (0.125, 4.0 * Tol));
                  Fixtures.Check_Row (Table, R, Got, Bad);
                  if Fixtures.Field (Table, R, "period") = "tau"
                    and then Tol > 1.0e-13
                  then
                     Got.Value.Data := O + 2.0 * 3.141592653589793;
                     Fixtures.Check_Row (Table, R, Got, Wrapped);
                  end if;
               end;
            elsif Want'Length > 13 then
               Got.Fault := Ricemath_Sky.Invalid ("wrong name", "test");
               Fixtures.Check_Row (Table, R, Got, Names);
            end if;
         end;
      end loop;
      Assert (Bad.Rows > 0 and Bad.Failed = Bad.Rows,
              "finite values outside tolerance accepted");
      Assert (Wrapped.Rows > 0 and Wrapped.Failed = 0,
              "periodic equivalents rejected");
      Assert (Names.Rows > 0 and Names.Failed = Names.Rows,
              "wrong invalid-input field accepted");
   end Bound_Guards;

   --  Given wrong results, when replayed, then failure names the source line.
   procedure Replay_Guards (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixtures.Table :=
        Fixtures.Read ("../tests/fixtures/values.tsv");
      function Wrong (Tab : Fixtures.Table; R : Fixtures.Row)
         return Fixtures.Outcome
      is
         pragma Unreferenced (Tab, R);
      begin
         return ((Fixtures.Finite, 0.0),
                 Ricemath_Sky.Invalid ("wrong field", "test"));
      end Wrong;
      Counts : Fixtures.Report;
   begin
      begin
         Counts := Fixtures.Replay (Table, "tt_from_ut1", Wrong'Access);
         Assert (False, "wrong replay accepted" & Counts.Rows'Image);
      exception
         when E : Fixtures.Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index
                      (Ada.Exceptions.Exception_Message (E), "line") > 0,
                    "replay lacks line number");
      end;
      begin
         Counts := Fixtures.Replay (Table, "no such function", Wrong'Access);
         Assert (False, "empty replay accepted" & Counts.Rows'Image);
      exception
         when Fixtures.Fixture_Error => null;
      end;
      begin
         declare
            N : constant Fixtures.Number := Fixtures.Parse ("bad", 9);
         begin
            Assert (False, "bad number accepted" & N.Kind'Image);
         end;
      exception
         when E : Fixtures.Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index
                      (Ada.Exceptions.Exception_Message (E), "line 9") > 0,
                    "number lacks line number");
      end;
   end Replay_Guards;

   overriding
   procedure Register_Tests (T : in out Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Replay_Rules'Unrestricted_Access, "replay rules");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Replay_Guards'Unrestricted_Access, "replay rejects wrong results");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Bound_Guards'Unrestricted_Access, "bounds, periods and names");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Reader'Unrestricted_Access, "fixture shape");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Float_Helpers'Unrestricted_Access, "Float helpers");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Fixture_Math'Unrestricted_Access, "fixture math tolerance");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Bad_Rows'Unrestricted_Access, "bad rows and numbers");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Math_Helpers'Unrestricted_Access, "float helpers");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Reader, math and replay");
   end Name;
end Support_Tests;
