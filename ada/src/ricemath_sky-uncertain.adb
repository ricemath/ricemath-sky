package body Ricemath_Sky.Uncertain
  with SPARK_Mode => Off  --  string handling
is

   function Make_Note (Kind : Note_Kind; Text_In : String) return Note is
      N : Note;
      L : constant Natural := Natural'Min (Text_In'Length, Text'Length);
   begin
      N.Kind := Kind;
      N.Len := L;
      N.Name (1 .. L) := Text_In (Text_In'First .. Text_In'First + L - 1);
      return N;
   end Make_Note;

   function Image (N : Note) return String is
   begin
      case N.Kind is
         when None =>
            return "";
         when Near_Limit =>
            return "near_limit: " & N.Name (1 .. N.Len);
         when Unavailable =>
            return "unavailable: " & N.Name (1 .. N.Len);
      end case;
   end Image;

   function Value (P : Propagated) return Real is
   begin
      if P.Note.Kind = Unavailable then
         raise Binding_Error with Image (P.Note);
      end if;
      return P.Raw;
   end Value;

end Ricemath_Sky.Uncertain;
