pragma Warnings (Off);
pragma Ada_95;
pragma Source_File_Name (ada_main, Spec_File_Name => "b__sky_example_main.ads");
pragma Source_File_Name (ada_main, Body_File_Name => "b__sky_example_main.adb");
pragma Suppress (Overflow_Check);
with Ada.Exceptions;

package body ada_main is

   E069 : Short_Integer; pragma Import (Ada, E069, "system__os_lib_E");
   E016 : Short_Integer; pragma Import (Ada, E016, "ada__exceptions_E");
   E012 : Short_Integer; pragma Import (Ada, E012, "system__soft_links_E");
   E010 : Short_Integer; pragma Import (Ada, E010, "system__exception_table_E");
   E035 : Short_Integer; pragma Import (Ada, E035, "ada__containers_E");
   E064 : Short_Integer; pragma Import (Ada, E064, "ada__io_exceptions_E");
   E025 : Short_Integer; pragma Import (Ada, E025, "ada__numerics_E");
   E007 : Short_Integer; pragma Import (Ada, E007, "ada__strings_E");
   E053 : Short_Integer; pragma Import (Ada, E053, "ada__strings__maps_E");
   E056 : Short_Integer; pragma Import (Ada, E056, "ada__strings__maps__constants_E");
   E040 : Short_Integer; pragma Import (Ada, E040, "interfaces__c_E");
   E019 : Short_Integer; pragma Import (Ada, E019, "system__exceptions_E");
   E080 : Short_Integer; pragma Import (Ada, E080, "system__object_reader_E");
   E047 : Short_Integer; pragma Import (Ada, E047, "system__dwarf_lines_E");
   E099 : Short_Integer; pragma Import (Ada, E099, "system__soft_links__initialize_E");
   E034 : Short_Integer; pragma Import (Ada, E034, "system__traceback__symbolic_E");
   E168 : Short_Integer; pragma Import (Ada, E168, "ada__assertions_E");
   E103 : Short_Integer; pragma Import (Ada, E103, "ada__strings__utf_encoding_E");
   E111 : Short_Integer; pragma Import (Ada, E111, "ada__tags_E");
   E006 : Short_Integer; pragma Import (Ada, E006, "ada__strings__text_buffers_E");
   E119 : Short_Integer; pragma Import (Ada, E119, "ada__streams_E");
   E131 : Short_Integer; pragma Import (Ada, E131, "system__file_control_block_E");
   E130 : Short_Integer; pragma Import (Ada, E130, "system__finalization_root_E");
   E128 : Short_Integer; pragma Import (Ada, E128, "ada__finalization_E");
   E127 : Short_Integer; pragma Import (Ada, E127, "system__file_io_E");
   E117 : Short_Integer; pragma Import (Ada, E117, "ada__text_io_E");
   E172 : Short_Integer; pragma Import (Ada, E172, "ricemath_sky__math_E");
   E170 : Short_Integer; pragma Import (Ada, E170, "ricemath_sky__frames_E");
   E175 : Short_Integer; pragma Import (Ada, E175, "ricemath_sky__illumination_E");
   E179 : Short_Integer; pragma Import (Ada, E179, "ricemath_sky__parallax_E");
   E187 : Short_Integer; pragma Import (Ada, E187, "ricemath_sky__riseset_E");
   E181 : Short_Integer; pragma Import (Ada, E181, "ricemath_sky__time_E");
   E177 : Short_Integer; pragma Import (Ada, E177, "ricemath_sky__moon_E");
   E185 : Short_Integer; pragma Import (Ada, E185, "ricemath_sky__sun_E");
   E183 : Short_Integer; pragma Import (Ada, E183, "ricemath_sky__phases_E");
   E189 : Short_Integer; pragma Import (Ada, E189, "ricemath_sky__sun_events_E");
   E133 : Short_Integer; pragma Import (Ada, E133, "sky_example_E");

   Sec_Default_Sized_Stacks : array (1 .. 1) of aliased System.Secondary_Stack.SS_Stack (System.Parameters.Runtime_Default_Sec_Stack_Size);

   Local_Priority_Specific_Dispatching : constant String := "";
   Local_Interrupt_States : constant String := "";

   Is_Elaborated : Boolean := False;

   procedure finalize_library is
   begin
      E117 := E117 - 1;
      declare
         procedure F1;
         pragma Import (Ada, F1, "ada__text_io__finalize_spec");
      begin
         F1;
      end;
      declare
         procedure F2;
         pragma Import (Ada, F2, "system__file_io__finalize_body");
      begin
         E127 := E127 - 1;
         F2;
      end;
      declare
         procedure Reraise_Library_Exception_If_Any;
            pragma Import (Ada, Reraise_Library_Exception_If_Any, "__gnat_reraise_library_exception_if_any");
      begin
         Reraise_Library_Exception_If_Any;
      end;
   end finalize_library;

   procedure adafinal is
      procedure s_stalib_adafinal;
      pragma Import (Ada, s_stalib_adafinal, "system__standard_library__adafinal");

      procedure Runtime_Finalize;
      pragma Import (C, Runtime_Finalize, "__gnat_runtime_finalize");

   begin
      if not Is_Elaborated then
         return;
      end if;
      Is_Elaborated := False;
      Runtime_Finalize;
      s_stalib_adafinal;
   end adafinal;

   type No_Param_Proc is access procedure;
   pragma Favor_Top_Level (No_Param_Proc);

   procedure adainit is
      Main_Priority : Integer;
      pragma Import (C, Main_Priority, "__gl_main_priority");
      Time_Slice_Value : Integer;
      pragma Import (C, Time_Slice_Value, "__gl_time_slice_val");
      WC_Encoding : Character;
      pragma Import (C, WC_Encoding, "__gl_wc_encoding");
      Locking_Policy : Character;
      pragma Import (C, Locking_Policy, "__gl_locking_policy");
      Queuing_Policy : Character;
      pragma Import (C, Queuing_Policy, "__gl_queuing_policy");
      Task_Dispatching_Policy : Character;
      pragma Import (C, Task_Dispatching_Policy, "__gl_task_dispatching_policy");
      Priority_Specific_Dispatching : System.Address;
      pragma Import (C, Priority_Specific_Dispatching, "__gl_priority_specific_dispatching");
      Num_Specific_Dispatching : Integer;
      pragma Import (C, Num_Specific_Dispatching, "__gl_num_specific_dispatching");
      Main_CPU : Integer;
      pragma Import (C, Main_CPU, "__gl_main_cpu");
      Interrupt_States : System.Address;
      pragma Import (C, Interrupt_States, "__gl_interrupt_states");
      Num_Interrupt_States : Integer;
      pragma Import (C, Num_Interrupt_States, "__gl_num_interrupt_states");
      Unreserve_All_Interrupts : Integer;
      pragma Import (C, Unreserve_All_Interrupts, "__gl_unreserve_all_interrupts");
      Detect_Blocking : Integer;
      pragma Import (C, Detect_Blocking, "__gl_detect_blocking");
      Default_Stack_Size : Integer;
      pragma Import (C, Default_Stack_Size, "__gl_default_stack_size");
      Default_Secondary_Stack_Size : System.Parameters.Size_Type;
      pragma Import (C, Default_Secondary_Stack_Size, "__gnat_default_ss_size");
      Bind_Env_Addr : System.Address;
      pragma Import (C, Bind_Env_Addr, "__gl_bind_env_addr");

      procedure Runtime_Initialize (Install_Handler : Integer);
      pragma Import (C, Runtime_Initialize, "__gnat_runtime_initialize");

      Finalize_Library_Objects : No_Param_Proc;
      pragma Import (C, Finalize_Library_Objects, "__gnat_finalize_library_objects");
      Binder_Sec_Stacks_Count : Natural;
      pragma Import (Ada, Binder_Sec_Stacks_Count, "__gnat_binder_ss_count");
      Default_Sized_SS_Pool : System.Address;
      pragma Import (Ada, Default_Sized_SS_Pool, "__gnat_default_ss_pool");

   begin
      if Is_Elaborated then
         return;
      end if;
      Is_Elaborated := True;
      Main_Priority := -1;
      Time_Slice_Value := -1;
      WC_Encoding := 'b';
      Locking_Policy := ' ';
      Queuing_Policy := ' ';
      Task_Dispatching_Policy := ' ';
      Priority_Specific_Dispatching :=
        Local_Priority_Specific_Dispatching'Address;
      Num_Specific_Dispatching := 0;
      Main_CPU := -1;
      Interrupt_States := Local_Interrupt_States'Address;
      Num_Interrupt_States := 0;
      Unreserve_All_Interrupts := 0;
      Detect_Blocking := 0;
      Default_Stack_Size := -1;

      ada_main'Elab_Body;
      Default_Secondary_Stack_Size := System.Parameters.Runtime_Default_Sec_Stack_Size;
      Binder_Sec_Stacks_Count := 1;
      Default_Sized_SS_Pool := Sec_Default_Sized_Stacks'Address;

      Runtime_Initialize (1);

      Finalize_Library_Objects := finalize_library'access;

      Ada.Exceptions'Elab_Spec;
      System.Soft_Links'Elab_Spec;
      System.Exception_Table'Elab_Body;
      E010 := E010 + 1;
      Ada.Containers'Elab_Spec;
      E035 := E035 + 1;
      Ada.Io_Exceptions'Elab_Spec;
      E064 := E064 + 1;
      Ada.Numerics'Elab_Spec;
      E025 := E025 + 1;
      Ada.Strings'Elab_Spec;
      E007 := E007 + 1;
      Ada.Strings.Maps'Elab_Spec;
      E053 := E053 + 1;
      Ada.Strings.Maps.Constants'Elab_Spec;
      E056 := E056 + 1;
      Interfaces.C'Elab_Spec;
      E040 := E040 + 1;
      System.Exceptions'Elab_Spec;
      E019 := E019 + 1;
      System.Object_Reader'Elab_Spec;
      E080 := E080 + 1;
      System.Dwarf_Lines'Elab_Spec;
      E047 := E047 + 1;
      System.Os_Lib'Elab_Body;
      E069 := E069 + 1;
      System.Soft_Links.Initialize'Elab_Body;
      E099 := E099 + 1;
      E012 := E012 + 1;
      System.Traceback.Symbolic'Elab_Body;
      E034 := E034 + 1;
      E016 := E016 + 1;
      Ada.Assertions'Elab_Spec;
      E168 := E168 + 1;
      Ada.Strings.Utf_Encoding'Elab_Spec;
      E103 := E103 + 1;
      Ada.Tags'Elab_Spec;
      Ada.Tags'Elab_Body;
      E111 := E111 + 1;
      Ada.Strings.Text_Buffers'Elab_Spec;
      E006 := E006 + 1;
      Ada.Streams'Elab_Spec;
      E119 := E119 + 1;
      System.File_Control_Block'Elab_Spec;
      E131 := E131 + 1;
      System.Finalization_Root'Elab_Spec;
      E130 := E130 + 1;
      Ada.Finalization'Elab_Spec;
      E128 := E128 + 1;
      System.File_Io'Elab_Body;
      E127 := E127 + 1;
      Ada.Text_Io'Elab_Spec;
      Ada.Text_Io'Elab_Body;
      E117 := E117 + 1;
      E172 := E172 + 1;
      E170 := E170 + 1;
      E175 := E175 + 1;
      E179 := E179 + 1;
      E187 := E187 + 1;
      E181 := E181 + 1;
      E177 := E177 + 1;
      E185 := E185 + 1;
      E183 := E183 + 1;
      E189 := E189 + 1;
      Sky_Example'Elab_Body;
      E133 := E133 + 1;
   end adainit;

   procedure Ada_Main_Program;
   pragma Import (Ada, Ada_Main_Program, "_ada_sky_example_main");

   function main
     (argc : Integer;
      argv : System.Address;
      envp : System.Address)
      return Integer
   is
      procedure Initialize (Addr : System.Address);
      pragma Import (C, Initialize, "__gnat_initialize");

      procedure Finalize;
      pragma Import (C, Finalize, "__gnat_finalize");
      SEH : aliased array (1 .. 2) of Integer;

      Ensure_Reference : aliased System.Address := Ada_Main_Program_Name'Address;
      pragma Volatile (Ensure_Reference);

   begin
      if gnat_argc = 0 then
         gnat_argc := argc;
         gnat_argv := argv;
      end if;
      gnat_envp := envp;

      Initialize (SEH'Address);
      adainit;
      Ada_Main_Program;
      adafinal;
      Finalize;
      return (gnat_exit_status);
   end;

--  BEGIN Object file/option list
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/obj/lib/ricemath_sky.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/obj/lib/ricemath_sky-math.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/obj/lib/ricemath_sky-types.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/obj/lib/ricemath_sky-frames.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/obj/lib/ricemath_sky-illumination.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/obj/lib/ricemath_sky-parallax.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/obj/lib/ricemath_sky-riseset.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/obj/lib/ricemath_sky-time.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/obj/lib/ricemath_sky-moon.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/obj/lib/ricemath_sky-sun.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/obj/lib/ricemath_sky-phases.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/obj/lib/ricemath_sky-sun_events.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/ada/obj/example/sky_example.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/ada/obj/example/sky_example_main.o
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/ada/obj/example/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/ada/obj/example/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-130933-17bfad4a0638482eaebf9948a8ba1709/demand-fa6a573c85184ce58ee9d8a7cbef4d5c-20261215-051537/work/obj/lib/
   --   -L/usr/lib/gcc/x86_64-linux-gnu/14/adalib/
   --   -shared
   --   -lgnat-14
   --   -lm
   --   -ldl
--  END Object file/option list   

end ada_main;
