with Ada.Characters.Handling;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with Ricemath_Sky.Math;

package body Fixtures is
   use type Ricemath_Sky.Error_Kind;
   package Math is new Ricemath_Sky.Math (Long_Float);

   procedure Bad (Line : Positive; Why : String) is
   begin
      raise Fixture_Error with "fixture line" & Line'Image & ": " & Why;
   end Bad;

   procedure Append_Line (T : in out Table; Text : String; Line : Positive) is
      Fields : Strings.Vector;
      Start : Positive := Text'First;
      Last : Integer := Text'Last;
   begin
      if Text'Length > 0 and then Text (Text'First) = '#' then
         return;
      end if;
      if Last >= Start and then Text (Last) = ASCII.CR then
         Last := Last - 1;
      end if;
      for I in Start .. Last loop
         if Text (I) = ASCII.HT then
            Fields.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Fields.Append (Text (Start .. Last));
      if T.Columns.Is_Empty then
         T.Columns := Fields;
      elsif Natural (Fields.Length) /= Natural (T.Columns.Length) then
         Bad (Line, "wrong field count");
      else
         T.Rows.Append (Row'(Fields, Line));
      end if;
   end Append_Line;

   function Read (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      T : Table;
      Line : Positive := 1;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append_Line (T, Ada.Text_IO.Get_Line (File), Line);
         Line := Line + 1;
      end loop;
      Ada.Text_IO.Close (File);
      if T.Columns.Is_Empty then
         Bad (Line, "no header");
      end if;
      return T;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Col (T : Table; Name : String) return Natural is
   begin
      for I in T.Columns.First_Index .. T.Columns.Last_Index loop
         if T.Columns.Element (I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Col;

   function Field (T : Table; R : Row; Name : String) return String is
      Index : constant Natural := Col (T, Name);
   begin
      if Index = 0 then
         Bad (R.Line, "no column " & Name);
      end if;
      return R.Fields.Element (Index);
   end Field;

   function Parse (Text : String; Line : Positive := 1) return Number is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      if Lower = "-" then
         return (Kind => Missing, Data => 0.0);
      elsif Lower = "nan" then
         return (Kind => Not_A_Number, Data => 0.0);
      elsif Lower = "inf" or else Lower = "+inf" then
         return (Kind => Positive_Infinity, Data => 0.0);
      elsif Lower = "-inf" then
         return (Kind => Negative_Infinity, Data => 0.0);
      end if;
      return (Kind => Finite, Data => Long_Float'Value (Text));
   exception
      when Constraint_Error =>
         Bad (Line, "bad number " & Text);
         return (Kind => Missing, Data => 0.0);
   end Parse;

   function Args (T : Table; R : Row) return Numbers is
      Result : Numbers (1 .. 7);
      Count : Natural := 0;
   begin
      for I in 1 .. 7 loop
         declare
            N : constant Number := Parse
              (Field (T, R, "a" & Character'Val (Character'Pos ('0') + I)),
               R.Line);
         begin
            if N.Kind /= Missing then
               Count := Count + 1;
               Result (Count) := N;
            end if;
         end;
      end loop;
      return Result (1 .. Count);
   end Args;

   function Difference
     (Y, O : Long_Float; Period : String) return Long_Float
   is
      Pi : constant Long_Float := 3.141592653589793;
      Tau : constant Long_Float := 2.0 * Pi;
      D : Long_Float := Y - O;
   begin
      if Period = "tau" then
         D := Math.Wrap_Tau (D);
         if D > Pi then
            D := D - Tau;
         end if;
      end if;
      return D;
   end Difference;

   function Error_Matches (Got : Ricemath_Sky.Error; Want : String)
      return Boolean
   is
      Prefix : constant String := "InvalidInput:";
   begin
      if Want'Length > Prefix'Length
        and then Want (Want'First .. Want'First + Prefix'Length - 1) = Prefix
      then
         return Got.Kind = Ricemath_Sky.Invalid_Input
           and then Ricemath_Sky.Image (Got.Name) =
             Want (Want'First + Prefix'Length .. Want'Last);
      end if;
      return Want = "NoValue" and then Got.Kind = Ricemath_Sky.No_Value;
   end Error_Matches;

   procedure Check_Row
     (T : Table; R : Row; Got : Outcome; Counts : in out Report)
   is
      Want : constant String := Field (T, R, "error");
      Passed : Boolean;
   begin
      Counts.Rows := Counts.Rows + 1;
      if Want = "Absent" then
         Counts.Absent_Rows := Counts.Absent_Rows + 1;
         Passed := Got.Fault.Kind = Ricemath_Sky.Ok
           and then Got.Value.Kind = Missing;
      elsif Want /= "-" then
         Counts.Error_Rows := Counts.Error_Rows + 1;
         Passed := Error_Matches (Got.Fault, Want);
      elsif Got.Fault.Kind /= Ricemath_Sky.Ok
        or else Got.Value.Kind /= Finite
      then
         Passed := False;
      else
         declare
            O : constant Number := Parse (Field (T, R, "o"), R.Line);
            Tol : constant Number := Parse (Field (T, R, "tol"), R.Line);
            X : constant Number := Parse (Field (T, R, "x"), R.Line);
            Period : constant String := Field (T, R, "period");
            D : constant Long_Float :=
              abs Difference (Got.Value.Data, O.Data, Period);
         begin
            Passed := O.Kind = Finite and then Tol.Kind = Finite
              and then Tol.Data >= 0.0 and then D <= Tol.Data;
            if Tol.Data > 0.0 then
               Counts.Worst := Long_Float'Max (Counts.Worst, D / Tol.Data);
            end if;
            if X.Kind /= Missing then
               Counts.X_Rows := Counts.X_Rows + 1;
               Passed := Passed and then X.Kind = Finite
                 and then abs Difference (Got.Value.Data, X.Data, Period)
                 <= Tol.Data + abs Difference (X.Data, O.Data, Period);
            end if;
         end;
      end if;
      if not Passed then
         Counts.Failed := Counts.Failed + 1;
      end if;
   end Check_Row;

   function Replay
     (T : Table; Func : String;
      Call : not null access function (T : Table; R : Row) return Outcome)
      return Report
   is
      Counts : Report;
      Failures : Unbounded_String;
      Before : Natural;
   begin
      for R of T.Rows loop
         if Field (T, R, "function") = Func then
            Before := Counts.Failed;
            Check_Row (T, R, Call (T, R), Counts);
            if Counts.Failed > Before then
               Append (Failures, " line" & R.Line'Image);
            end if;
         end if;
      end loop;
      if Counts.Rows = 0 then
         raise Fixture_Error with "no rows of " & Func;
      elsif Counts.Failed > 0 then
         raise Fixture_Error with "failed rows:" & To_String (Failures);
      end if;
      return Counts;
   end Replay;
end Fixtures;
