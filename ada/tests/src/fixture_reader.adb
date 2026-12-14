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

end Fixture_Reader;
