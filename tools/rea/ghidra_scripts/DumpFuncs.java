//@category Custom
import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Function;
import java.io.File;
import java.io.FileWriter;
import java.io.PrintWriter;

public class DumpFuncs extends GhidraScript {
    @Override
    public void run() throws Exception {
        String outPath = "/tmp/kn-funcs.txt";
        String[] args = getScriptArgs();
        if (args.length > 0) outPath = args[0];
        File out = new File(outPath);
        int n = 0;
        try (PrintWriter w = new PrintWriter(new FileWriter(out))) {
            for (Function f : currentProgram.getFunctionManager().getFunctions(true)) {
                w.println(f.getEntryPoint() + "\t" + f.getName());
                n++;
            }
        }
        println("dumped " + n + " functions to " + outPath);
    }
}
