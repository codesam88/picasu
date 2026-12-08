package at.forsyte.apalache.tla.passes.imp

import at.forsyte.apalache.infra.passes.Pass
import at.forsyte.apalache.io.lir.{TlaWriter, TlaWriterFactory}
import at.forsyte.apalache.tla.lir.TlaModule
import java.io.File

trait PassWithOutputs extends Pass {
  def writeOut(writerFactory: TlaWriterFactory, module: TlaModule): Unit = {
    val passNumString = f"${passNumber}%02d"
    val m = module.copy(name = s"${passNumString}_Out${name}")
    writerFactory.writeModuleToTla(m, TlaWriter.STANDARD_MODULES, None)
    if (passNumber >= 10) {
      try writerFactory.writeModuleToJson(m, TlaWriter.STANDARD_MODULES, None)
      catch { case _: Throwable => () }
    }
  }
}
