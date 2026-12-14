with Ada.Strings;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Reader is

   function Split (Line : String) return Fields.Vector is
      Result : Fields.Vector;
      Start  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Result.Append (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Line (Start .. Line'Last));
      return Result;
   end Split;

   procedure Add_Line
     (Data : in out Table; Line : String; Line_Number : Positive)
   is
      Parts : Fields.Vector;
   begin
      if Line'Length > 0 and then Line (Line'First) = '#' then
         return;
      end if;
      Parts := Split (Line);
      if Data.Columns.Is_Empty then
         Data.Columns := Parts;
      elsif Natural (Parts.Length) /= Natural (Data.Columns.Length) then
         raise Parse_Error with "fixture line " &
           Ada.Strings.Fixed.Trim (Line_Number'Image, Ada.Strings.Both) &
           ": wrong field count";
      else
         Data.Rows.Append (Parts);
      end if;
   end Add_Line;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Line   : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Line := Line + 1;
         Add_Line (Result, Ada.Text_IO.Get_Line (File), Line);
      end loop;
      Ada.Text_IO.Close (File);
      if Result.Columns.Is_Empty then
         raise Parse_Error with "fixture has no header";
      end if;
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Column (Data : Table; Name : String) return Natural is
   begin
      for I in Data.Columns.First_Index .. Data.Columns.Last_Index loop
         if Data.Columns.Element (I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Field (Row : Fields.Vector; Index : Positive) return String
   is (Row.Element (Index));

   function Number (Text : String) return Long_Float is
      function From_Bits is new Ada.Unchecked_Conversion
        (Interfaces.Unsigned_64, Long_Float);
   begin
      if Text = "nan" or else Text = "NaN" then
         return From_Bits (16#7FF8_0000_0000_0000#);
      elsif Text = "inf" or else Text = "+inf" then
         return From_Bits (16#7FF0_0000_0000_0000#);
      elsif Text = "-inf" then
         return From_Bits (16#FFF0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Parse_Error with "bad fixture number: " & Text;
   end Number;

   function Optional_Number (Text : String) return Optional_Value is
   begin
      if Text = "-" then
         return (Present => False);
      end if;
      return (Present => True, Value => Number (Text));
   end Optional_Number;

   function Difference
     (Y, O : Long_Float; Period : String) return Long_Float
   is
      Pi  : constant Long_Float := 3.141592653589793;
      Tau : constant Long_Float := 2.0 * Pi;
      D   : constant Long_Float := Y - O;
      R   : Long_Float;
   begin
      if Period /= "tau" then
         return D;
      end if;
      if D /= D or else abs D > Long_Float'Last then
         return Number ("nan");
      end if;
      R := Long_Float'Remainder (D, Tau);
      --  Convert the nearest remainder to Rust's Euclidean remainder.
      if D > 0.0 and then R < 0.0 then
         R := R + Tau;
      elsif D < 0.0 and then R > 0.0 then
         R := R - Tau;
      end if;
      if R < 0.0 then
         R := R + Tau;
      end if;
      if R > Pi then
         R := R - Tau;
      end if;
      return R;
   end Difference;

   procedure Check_Row
     (Data : Table; Row : Fields.Vector; Got : Outcome; Counts : in out Report)
   is
      use Ricemath_Sky;
      function Col (Name : String) return String
      is (Field (Row, Column (Data, Name)));
      procedure Check (Condition : Boolean) is
      begin
         if not Condition then
            Counts.Failures := Counts.Failures + 1;
         end if;
      end Check;
      Want : constant String := Col ("error");
      Good : Boolean := False;
      O, Tol, D : Long_Float;
      X : Optional_Value;
   begin
      if Want = "Absent" then
         Counts.Absent_Rows := Counts.Absent_Rows + 1;
         Check (Got.Fault.Kind = Ok and then not Got.Result.Present);
      elsif Want /= "-" then
         Counts.Error_Rows := Counts.Error_Rows + 1;
         if Want'Length > 13 and then
           Want (Want'First .. Want'First + 12) = "InvalidInput:"
         then
            Good := Got.Fault.Kind = Invalid_Input and then
              Image (Got.Fault.Name) = Want (Want'First + 13 .. Want'Last);
         else
            Good := Want = "NoValue" and then Got.Fault.Kind = No_Value;
         end if;
         Check (Good);
      elsif Got.Fault.Kind /= Ok or else not Got.Result.Present then
         Check (False);
      else
         O := Number (Col ("o"));
         Tol := Number (Col ("tol"));
         D := abs Difference (Got.Result.Value, O, Col ("period"));
         if Tol > 0.0 then
            Counts.Worst := Long_Float'Max (Counts.Worst, D / Tol);
         end if;
         Check (D <= Tol);
         X := Optional_Number (Col ("x"));
         if X.Present then
            Counts.X_Rows := Counts.X_Rows + 1;
            Check (abs Difference (Got.Result.Value, X.Value, Col ("period"))
                   <= Tol + abs Difference (X.Value, O, Col ("period")));
         end if;
      end if;
   end Check_Row;

   function Replay (Data : Table; Function_Name : String) return Report is
      Counts : Report;
      Cf : constant Positive := Column (Data, "function");
   begin
      for Row of Data.Rows loop
         if Field (Row, Cf) = Function_Name then
            Counts.Rows := Counts.Rows + 1;
            Check_Row (Data, Row, Call (Row), Counts);
         end if;
      end loop;
      if Counts.Rows = 0 then
         raise Parse_Error with "no fixture rows for " & Function_Name;
      end if;
      return Counts;
   end Replay;

end Fixture_Reader;
