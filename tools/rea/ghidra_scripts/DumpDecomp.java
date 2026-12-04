//@category Custom
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Function;
import java.io.File;
import java.io.FileWriter;
import java.io.PrintWriter;

public class DumpDecomp extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            printerr("用法: DumpDecomp.java <输出文件> <函数名关键字> [最大函数数]");
            return;
        }
        String outPath = args[0];
        String pattern = args[1].toLowerCase();
        int limit = args.length > 2 ? Integer.parseInt(args[2]) : 50;

        DecompInterface dec = new DecompInterface();
        dec.openProgram(currentProgram);

        int n = 0;
        try (PrintWriter w = new PrintWriter(new FileWriter(new File(outPath)))) {
            for (Function f : currentProgram.getFunctionManager().getFunctions(true)) {
                if (n >= limit) break;
                String name = f.getName().toLowerCase();
                if (!name.contains(pattern)) continue;
                w.println("// ===== " + f.getEntryPoint() + "  " + f.getName() + " =====");
                DecompileResults r = dec.decompileFunction(f, 60, monitor);
                if (r != null && r.decompileCompleted()) {
                    w.println(r.getDecompiledFunction().getC());
                } else {
                    w.println("// decompile failed");
                }
                w.println();
                n++;
            }
        }
        dec.dispose();
        println("decompiled " + n + " functions matching '" + pattern + "' to " + outPath);
    }
}
