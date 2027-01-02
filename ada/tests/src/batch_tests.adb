with AUnit.Assertions;
with Ricemath_Sky.Frames;
with Ricemath_Sky.Illumination;
with Ricemath_Sky.Time;

package body Batch_Tests is

   use AUnit.Assertions;
   use type Ricemath_Sky.Error_Kind;

   package Tm is new Ricemath_Sky.Time (Real, Sky);
   package Fr is new Ricemath_Sky.Frames (Real, Sky);
   package Il is new Ricemath_Sky.Illumination (Real, Sky);

   subtype Table is Sky.Real_Array;

   --  What the scalar call gives, as a value or NaN, and its error.
   type Scalar_Answer is record
      Value : Real := 0.0;
      Fault : Ricemath_Sky.Error;
   end record;

   type Input_Kind is (Jd, Angle, Seconds);

   --  The K-th valid input of each kind.
   function Input (Kind : Input_Kind; K : Natural) return Real is
     (case Kind is
         when Jd      => Sky.J2000 + Real (K) * 37.25 - 1_000.0,
         when Angle   => Real (K mod 31) * 0.1,
         when Seconds => Real (K) * 0.75 - 20.0);

   function Make (Kind : Input_Kind; N : Natural) return Table is
      R : Table (0 .. N - 1);
   begin
      for K in R'Range loop
         R (K) := Input (Kind, K);
      end loop;
      return R;
   end Make;

   function Bad_Value return Real is
      Big : Real := Real'Last;
   begin
      Big := Big * Real'Max (2.0, Big / Big);
      return Big;  --  infinity
   end Bad_Value;

   Lengths : constant array (1 .. 4) of Natural := [0, 1, 64, 65];

   --  Scalar answers of the calls, one per name.
   type Call is
     (Obliquity, Sidereal, Fraction, Tt_From_Ut1, Ut1_From_Tt);

   function One_Input (C : Call; A, D : Real) return Scalar_Answer is
      function Of_Real (R : Tm.Real_Results.Result) return Scalar_Answer is
        (if R.Ok then (R.Value, (Kind => Ricemath_Sky.Ok))
         else (0.0, R.Fault));
      function Of_Frames (R : Fr.Real_Results.Result) return Scalar_Answer is
        (if R.Ok then (R.Value, (Kind => Ricemath_Sky.Ok))
         else (0.0, R.Fault));
      function Of_Il (R : Il.Result) return Scalar_Answer is
        (if R.Ok then (R.Value, (Kind => Ricemath_Sky.Ok))
         else (0.0, R.Fault));
   begin
      case C is
         when Obliquity   => return Of_Frames (Fr.Mean_Obliquity (A));
         when Sidereal    =>
            return Of_Frames (Fr.Greenwich_Mean_Sidereal_Time (A));
         when Fraction    => return Of_Il (Il.Illuminated_Fraction (A));
         when Tt_From_Ut1 => return Of_Real (Tm.Tt_From_Ut1 (A, D));
         when Ut1_From_Tt => return Of_Real (Tm.Ut1_From_Tt (A, D));
      end case;
   end One_Input;

   procedure Run_Batch
     (C : Call; A, D : Table; Output : out Table;
      Bad : out Integer; Fault : out Ricemath_Sky.Error) is
   begin
      case C is
         when Obliquity   => Fr.Mean_Obliquity_Batch (A, Output, Bad, Fault);
         when Sidereal    =>
            Fr.Greenwich_Mean_Sidereal_Time_Batch (A, Output, Bad, Fault);
         when Fraction    =>
            Il.Illuminated_Fraction_Batch (A, Output, Bad, Fault);
         when Tt_From_Ut1 =>
            Tm.Tt_From_Ut1_Batch (A, D, Output, Bad, Fault);
         when Ut1_From_Tt =>
            Tm.Ut1_From_Tt_Batch (A, D, Output, Bad, Fault);
      end case;
   end Run_Batch;

   function Kind_Of (C : Call) return Input_Kind is
     (case C is
         when Obliquity | Sidereal | Tt_From_Ut1 | Ut1_From_Tt => Jd,
         when Fraction => Angle);

   --  Compare a batch with the scalar call for one call and one input table.
   procedure Compare (C : Call; A, D : Table; Bad_At : Integer) is
      Output : Table (0 .. A'Length - 1) := [others => 0.0];
      Bad    : Integer;
      Fault  : Ricemath_Sky.Error;
      Seen   : Integer := -1;
   begin
      Run_Batch (C, A, D, Output, Bad, Fault);
      for K in Output'Range loop
         declare
            S : constant Scalar_Answer :=
              One_Input (C, A (A'First + K), D (D'First + K));
         begin
            if S.Fault.Kind = Ricemath_Sky.Ok then
               Assert (Output (K) = S.Value, "batch bits equal scalar");
            else
               Assert (Output (K) /= Output (K), "invalid element is NaN");
               if Seen < 0 then
                  Seen := K;
                  Assert (Ricemath_Sky.Error_Text (Fault)
                          = Ricemath_Sky.Error_Text (S.Fault),
                          "error of the first invalid element");
               end if;
            end if;
         end;
      end loop;
      Assert (Bad = Seen and then Bad = Bad_At, "index of first invalid");
      Assert ((Fault.Kind = Ricemath_Sky.Ok) = (Bad < 0), "fault kind");
   end Compare;

   procedure Compare_Lengths (C : Call) is
   begin
      for N of Lengths loop
         Compare (C, Make (Kind_Of (C), N), Make (Seconds, N), -1);
      end loop;
   end Compare_Lengths;

   procedure Compare_Invalid (C : Call) is
      A : Table := Make (Kind_Of (C), 5);
      D : Table := Make (Seconds, 5);
   begin
      A (3) := Bad_Value;
      Compare (C, A, D, 3);
      A (3) := Input (Kind_Of (C), 3);
      D (2) := Bad_Value;
      Compare (C, A, D, (if C in Tt_From_Ut1 | Ut1_From_Tt then 2 else -1));
   end Compare_Invalid;

   procedure Test_Obliquity (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Compare_Lengths (Obliquity);
      Compare_Invalid (Obliquity);
   end Test_Obliquity;

   procedure Test_Sidereal (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Compare_Lengths (Sidereal);
      Compare_Invalid (Sidereal);
   end Test_Sidereal;

   procedure Test_Fraction (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Compare_Lengths (Fraction);
      Compare_Invalid (Fraction);
   end Test_Fraction;

   procedure Test_Tt (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Compare_Lengths (Tt_From_Ut1);
      Compare_Invalid (Tt_From_Ut1);
   end Test_Tt;

   procedure Test_Ut1 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Compare_Lengths (Ut1_From_Tt);
      Compare_Invalid (Ut1_From_Tt);
   end Test_Ut1;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Obliquity'Unrestricted_Access,
                        "Mean_Obliquity_Batch equals scalar");
      Register_Routine (T, Test_Sidereal'Unrestricted_Access,
                        "Greenwich_Mean_Sidereal_Time_Batch equals scalar");
      Register_Routine (T, Test_Fraction'Unrestricted_Access,
                        "Illuminated_Fraction_Batch equals scalar");
      Register_Routine (T, Test_Tt'Unrestricted_Access,
                        "Tt_From_Ut1_Batch equals scalar");
      Register_Routine (T, Test_Ut1'Unrestricted_Access,
                        "Ut1_From_Tt_Batch equals scalar");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format
        ("Batch calls, digits" & Integer'Image (Real'Digits));
   end Name;

end Batch_Tests;
